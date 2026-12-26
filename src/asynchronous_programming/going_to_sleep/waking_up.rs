//! # Waking Up
//!
//! > The condition that determines when to check back with a given future
//! > varies widely. ... To accommodate these many use cases, Rust introduces
//! > the notion of a `Waker`: a way to wake the executor to signal that
//! > progress can be made.
//!
//! > The primary method on `Waker` is `wake` (and the by-reference variant
//! > `wake_by_ref`), which should be called when the future can again make
//! > progress. ... whatever constructed the `Waker` gets to dictate what
//! > happens when `Waker::wake` is called, when a `Waker` is cloned, and when a
//! > `Waker` is dropped. This all happens through a manually implemented vtable
//! > ... you can see the building blocks in the `RawWakerVTable` type in the
//! > standard library.
//!
//! > The `&mut Context` contains the `Waker`. The argument is a `Context`, not
//! > a `Waker` directly, so that we can augment the asynchronous ecosystem
//! > with additional context for futures should that be deemed necessary.
//!
//! Listing 8-13 is the real [`std::future::Future`] trait: `poll` takes
//! `self: Pin<&mut Self>` and `cx: &mut Context<'_>`. A `Context` is just a
//! borrow of the executor-constructed [`Waker`]; [`ContextProbe`] shows that
//! the exact waker passed by the executor arrives in `poll`.
//!
//! The book describes `RawWakerVTable` as the raw building blocks: function
//! pointers for wake, wake-by-ref, clone, and drop, plus a raw data pointer
//! identifying the waker instance. Safe Rust usually meets this through
//! [`std::task::Wake`] and [`Waker::from`]: the executor implements `Wake` on
//! an `Arc<...>`, and the `Arc` pointer is the per-task data. [`WakeCounter`]
//! records the executor-defined effects of all four hooks (wake, wake by
//! reference, clone, and drop).

use std::collections::VecDeque;
use std::future::Future as StdFuture;
use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Wake, Waker};

/// A `Waker` implementation that counts how many times the executor was asked
/// to wake it.
///
/// This is an executor-defined waker: the effect of `wake` is whatever the
/// executor says it is. Here, the effect is incrementing an atomic counter.
#[derive(Debug, Default)]
pub struct WakeCounter {
    wakes: AtomicUsize,
}

impl WakeCounter {
    /// Creates a shared wake counter.
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    /// Returns a waker that increments this counter when woken.
    ///
    /// Cloning the returned `Waker` clones the underlying `Arc`; dropping the
    /// last clone drops the data, which is the waker's executor-defined `Drop`
    /// behavior.
    pub fn waker(self: &Arc<Self>) -> Waker {
        Waker::from(Arc::clone(self))
    }

    /// Returns how many wake signals have been delivered.
    pub fn wakes(&self) -> usize {
        self.wakes.load(Ordering::SeqCst)
    }
}

impl Wake for WakeCounter {
    fn wake(self: Arc<Self>) {
        self.wake_by_ref();
    }

    fn wake_by_ref(self: &Arc<Self>) {
        self.wakes.fetch_add(1, Ordering::SeqCst);
    }
}

/// A model runnable queue: each task has its own waker, and waking a task's
/// waker marks only that task as runnable.
///
/// This is what the book means when it says executors construct a separate
/// `Waker` for each task: the waker's data pointer identifies the task while
/// all tasks share the same wake implementation.
#[derive(Debug)]
pub struct TaskQueue {
    state: Mutex<QueueState>,
}

#[derive(Debug)]
struct QueueState {
    queued: Vec<bool>,
    order: VecDeque<usize>,
    wakes: Vec<usize>,
}

impl TaskQueue {
    /// Creates a runnable queue supporting `tasks` task IDs.
    pub fn new(tasks: usize) -> Arc<Self> {
        Arc::new(Self {
            state: Mutex::new(QueueState {
                queued: vec![false; tasks],
                order: VecDeque::new(),
                wakes: vec![0; tasks],
            }),
        })
    }

    /// Returns a waker whose wake signal marks `task` as runnable.
    pub fn waker(self: &Arc<Self>, task: usize) -> Waker {
        Waker::from(Arc::new(TaskWaker {
            queue: Arc::clone(self),
            task,
        }))
    }

    fn mark_runnable(&self, task: usize) {
        let mut state = self.state.lock().expect("task queue lock poisoned");
        state.wakes[task] += 1;
        if !state.queued[task] {
            state.queued[task] = true;
            state.order.push_back(task);
        }
    }

    /// Pops the next runnable task, if any.
    ///
    /// To be runnable again, the task must be woken again.
    pub fn pop(&self) -> Option<usize> {
        let mut state = self.state.lock().expect("task queue lock poisoned");
        let task = state.order.pop_front()?;
        state.queued[task] = false;
        Some(task)
    }

    /// Returns whether no task is currently runnable.
    pub fn is_empty(&self) -> bool {
        self.state
            .lock()
            .expect("task queue lock poisoned")
            .order
            .is_empty()
    }

    /// Returns how many wake signals were delivered for `task`.
    pub fn wake_count(&self, task: usize) -> usize {
        self.state.lock().expect("task queue lock poisoned").wakes[task]
    }
}

#[derive(Debug)]
struct TaskWaker {
    queue: Arc<TaskQueue>,
    task: usize,
}

impl Wake for TaskWaker {
    fn wake(self: Arc<Self>) {
        self.queue.mark_runnable(self.task);
    }

    fn wake_by_ref(self: &Arc<Self>) {
        self.queue.mark_runnable(self.task);
    }
}

/// Polls an `Unpin` future once using `waker`, mirroring an executor passing a
/// `Context` into `Future::poll`.
pub fn poll_with<F: StdFuture + Unpin>(future: &mut F, waker: &Waker) -> Poll<F::Output> {
    let mut cx = Context::from_waker(waker);
    Pin::new(future).poll(&mut cx)
}

/// A future that checks whether the executor passed the expected `Waker` in
/// `Context`.
pub struct ContextProbe {
    expected: Waker,
}

impl ContextProbe {
    /// Creates a future that compares the `Context`'s waker with `expected`.
    pub fn new(expected: Waker) -> Self {
        Self { expected }
    }
}

impl StdFuture for ContextProbe {
    type Output = bool;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<bool> {
        Poll::Ready(cx.waker().will_wake(&self.expected))
    }
}

/// Listing 8-13: the actual `Future` trait has `type Output` and
/// `fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>`.
///
/// The `Context` carries the executor's waker; a future that returns
/// `Pending` must arrange for `wake` to be called when it can make progress.
pub fn listing_8_13_poll_takes_context_with_a_waker() {
    let counter = WakeCounter::new();
    let waker = counter.waker();
    let expected = waker.clone();

    let mut probe = ContextProbe::new(expected);
    assert_eq!(poll_with(&mut probe, &waker), Poll::Ready(true));

    // A waker from a different executor task is a different waker.
    let other_counter = WakeCounter::new();
    let mut other_probe = ContextProbe::new(other_counter.waker());
    assert_eq!(poll_with(&mut other_probe, &waker), Poll::Ready(false));
}

/// `Waker` is generic over the executor: whatever constructed it defines what
/// `wake`, `wake_by_ref`, clone, and drop do.
///
/// `WakeCounter` implements those hooks through `std::task::Wake`; its `Arc`
/// is the per-waker data pointer, so cloning the `Waker` increments the strong
/// count and dropping it decrements the count, just as the clone/drop vtable
/// hooks would.
pub fn waker_clone_wake_and_drop_are_defined_by_the_executor() {
    let counter = WakeCounter::new();
    assert_eq!(Arc::strong_count(&counter), 1);

    let waker = counter.waker();
    let clone = waker.clone();
    assert_eq!(Arc::strong_count(&counter), 3);
    assert!(waker.will_wake(&clone));

    let other = WakeCounter::new();
    assert!(!waker.will_wake(&other.waker()));

    waker.wake_by_ref();
    assert_eq!(counter.wakes(), 1);

    clone.wake();
    assert_eq!(counter.wakes(), 2);
    assert_eq!(Arc::strong_count(&counter), 2);

    drop(waker);
    assert_eq!(Arc::strong_count(&counter), 1);
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn listing_8_13_poll_takes_context_with_a_waker_runs() {
        listing_8_13_poll_takes_context_with_a_waker();
    }

    #[test]
    fn waker_clone_wake_and_drop_are_defined_by_the_executor_runs() {
        waker_clone_wake_and_drop_are_defined_by_the_executor();
    }
}
