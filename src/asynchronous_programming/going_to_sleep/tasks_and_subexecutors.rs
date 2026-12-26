//! # Tasks and Subexecutors
//!
//! > The futures in an asynchronous program form a tree ... The root of each
//! > tree is the future you give to whatever the executor’s main “run” function
//! > is. These root futures are called _tasks_, and they are the only point of
//! > contact between the executor and the futures tree.
//!
//! > Executors generally construct a separate `Waker` for each task they poll
//! > so that when `wake` is later called, they know which task was just made
//! > runnable and can mark it as such. That is what the raw pointer in
//! > `RawWaker` is for—to differentiate between tasks while sharing the code
//! > for the various `Waker` methods.
//!
//! > The choice of which inner future to poll is often obvious, but not always.
//! > In the case of `async` / `await`, the future to poll is the one we’re
//! > blocked waiting for. But in a future that waits for the first of several
//! > futures to make progress (often called a _select_), or for all of a set of
//! > futures (often called a _join_), there are many options. A future that has
//! > to make such a choice is basically a subexecutor. ... these subexecutors
//! > often wrap the `Waker` they receive in `poll`’s `Context` with their own
//! > `Waker` type before they invoke `poll` on any inner future. In the
//! > wrapping code, they mark the future they just polled as runnable in their
//! > own state before they call `wake` on the original `Waker`.

use std::future::Future as StdFuture;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Wake, Waker};

use super::waking_up::{TaskQueue, WakeCounter, poll_with};

/// Each task gets a distinct waker; waking one marks only that task runnable.
pub fn tasks_get_separate_wakers() {
    let queue = TaskQueue::new(2);
    let task0 = queue.waker(0);
    let task1 = queue.waker(1);

    assert!(!task0.will_wake(&task1));
    let task0_clone = task0.clone();
    assert!(task0.will_wake(&task0_clone));

    task1.wake_by_ref();
    assert_eq!(queue.wake_count(0), 0);
    assert_eq!(queue.wake_count(1), 1);
    assert_eq!(queue.pop(), Some(1));
    assert_eq!(queue.pop(), None);
}

/// A shared manual signal used by [`SignalFuture`] in the select demo.
pub struct Signal {
    ready: AtomicBool,
    waker: Mutex<Option<Waker>>,
}

impl Signal {
    /// Creates an unfired signal.
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            ready: AtomicBool::new(false),
            waker: Mutex::new(None),
        })
    }

    /// Marks the signal ready and wakes the last future that waited on it.
    pub fn fire(&self) {
        self.ready.store(true, Ordering::SeqCst);
        let waker = self.waker.lock().expect("signal lock poisoned").take();
        if let Some(waker) = waker {
            waker.wake();
        }
    }
}

/// A test leaf future that resolves when its [`Signal`] fires, and records
/// each poll by label.
pub struct SignalFuture {
    label: &'static str,
    signal: Arc<Signal>,
    polls: Arc<Mutex<Vec<&'static str>>>,
}

impl SignalFuture {
    /// Creates a future labelled `label` waiting on `signal`.
    pub fn new(
        label: &'static str,
        signal: Arc<Signal>,
        polls: Arc<Mutex<Vec<&'static str>>>,
    ) -> Self {
        Self {
            label,
            signal,
            polls,
        }
    }
}

impl StdFuture for SignalFuture {
    type Output = &'static str;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<&'static str> {
        let this = self.get_mut();
        this.polls
            .lock()
            .expect("poll log lock poisoned")
            .push(this.label);
        if this.signal.ready.load(Ordering::SeqCst) {
            Poll::Ready(this.label)
        } else {
            *this.signal.waker.lock().expect("signal lock poisoned") = Some(cx.waker().clone());
            Poll::Pending
        }
    }
}

/// Which of the two inner futures of [`Select`] resolved first.
pub enum Selected<A, B> {
    /// The first future resolved.
    First(A),
    /// The second future resolved.
    Second(B),
}

struct SelectState {
    runnable: [bool; 2],
    outer_waker: Option<Waker>,
}

struct SelectWake {
    child: usize,
    state: Arc<Mutex<SelectState>>,
}

impl Wake for SelectWake {
    fn wake(self: Arc<Self>) {
        self.wake_by_ref();
    }

    fn wake_by_ref(self: &Arc<Self>) {
        let outer = {
            let mut state = self.state.lock().expect("select lock poisoned");
            state.runnable[self.child] = true;
            state.outer_waker.clone()
        };
        if let Some(waker) = outer {
            waker.wake();
        }
    }
}

/// A modeled `select` subexecutor: resolves with whichever inner future
/// finishes first.
///
/// It passes each child a wrapped waker. When a child wakes, the wrapper marks
/// that child runnable in [`Select`]'s own state and wakes the outer task; on
/// the next poll, `Select` polls only the child that woke.
pub struct Select<A, B> {
    first: Option<A>,
    second: Option<B>,
    state: Arc<Mutex<SelectState>>,
    child_wakers: [Waker; 2],
}

impl<A, B> Select<A, B> {
    /// Creates a select future over `first` and `second`.
    pub fn new(first: A, second: B) -> Self {
        let state = Arc::new(Mutex::new(SelectState {
            runnable: [true, true],
            outer_waker: None,
        }));
        let child_wakers = [
            Waker::from(Arc::new(SelectWake {
                child: 0,
                state: Arc::clone(&state),
            })),
            Waker::from(Arc::new(SelectWake {
                child: 1,
                state: Arc::clone(&state),
            })),
        ];
        Self {
            first: Some(first),
            second: Some(second),
            state,
            child_wakers,
        }
    }
}

impl<A, B> StdFuture for Select<A, B>
where
    A: StdFuture + Unpin,
    B: StdFuture + Unpin,
{
    type Output = Selected<A::Output, B::Output>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = self.get_mut();
        {
            let mut state = this.state.lock().expect("select lock poisoned");
            state.outer_waker = Some(cx.waker().clone());
        }

        for child in 0..2 {
            let should_poll = {
                let mut state = this.state.lock().expect("select lock poisoned");
                if state.runnable[child] {
                    state.runnable[child] = false;
                    true
                } else {
                    false
                }
            };
            if !should_poll {
                continue;
            }

            let child_waker = this.child_wakers[child].clone();
            let mut child_cx = Context::from_waker(&child_waker);

            if child == 0 {
                if let Some(first) = this.first.as_mut()
                    && let Poll::Ready(output) = Pin::new(first).poll(&mut child_cx)
                {
                    this.first = None;
                    return Poll::Ready(Selected::First(output));
                }
            } else if let Some(second) = this.second.as_mut()
                && let Poll::Ready(output) = Pin::new(second).poll(&mut child_cx)
            {
                this.second = None;
                return Poll::Ready(Selected::Second(output));
            }
        }

        Poll::Pending
    }
}

/// A select subexecutor wraps its child wakers: firing the second signal marks
/// only the second child runnable, wakes the outer task once, and the next
/// poll polls only that child.
pub fn select_subexecutor_polls_only_the_woken_child() {
    let alpha = Signal::new();
    let beta = Signal::new();
    let polls = Arc::new(Mutex::new(Vec::new()));

    let mut select = Select::new(
        SignalFuture::new("alpha", Arc::clone(&alpha), Arc::clone(&polls)),
        SignalFuture::new("beta", Arc::clone(&beta), Arc::clone(&polls)),
    );

    let outer_task = WakeCounter::new();
    let outer_waker = outer_task.waker();

    // First poll: both children are polled and both return Pending.
    assert!(poll_with(&mut select, &outer_waker).is_pending());
    assert_eq!(
        *polls.lock().expect("poll log lock poisoned"),
        ["alpha", "beta"]
    );
    assert_eq!(outer_task.wakes(), 0);

    // Only beta fires. Its wrapped waker marks beta runnable and wakes the
    // outer task once.
    beta.fire();
    assert_eq!(outer_task.wakes(), 1);

    // Polling the subexecutor again polls only beta, not alpha.
    let result = poll_with(&mut select, &outer_waker);
    assert!(matches!(result, Poll::Ready(Selected::Second("beta"))));
    assert_eq!(
        *polls.lock().expect("poll log lock poisoned"),
        ["alpha", "beta", "beta"]
    );
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn tasks_get_separate_wakers_runs() {
        tasks_get_separate_wakers();
    }

    #[test]
    fn select_subexecutor_polls_only_the_woken_child_runs() {
        select_subexecutor_polls_only_the_woken_child();
    }
}
