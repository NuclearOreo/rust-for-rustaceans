//! # What’s the Deal with Asynchrony?
//!
//! > Computers are fast. Really fast. So fast, in fact, that they spend most
//! > of their time waiting for things to happen. ... It’s waiting for a network
//! > packet to arrive, for the mouse to move, for the disk to finish writing
//! > some bytes, or maybe even just for a read from main memory to complete.
//!
//! > Synchronous interfaces allow your program (or rather, a single thread in
//! > your program) to execute only a single operation at a time; each operation
//! > has to wait for the previous synchronous operation to finish before it
//! > gets to run.
//!
//! > An interface that performs operations sequentially in this way is also
//! > often referred to as _blocking_, since the operation in the interface
//! > that has to wait for some external event to happen in order for it to
//! > make progress _blocks_ further execution until that event happens.
//!
//! > Multithreading gives you _concurrency_—the ability to have multiple
//! > independent operations that can be executed at any one time. ...
//! > concurrency means that the execution of your tasks is interleaved, whereas
//! > parallelism means that multiple tasks are executing at the same time.
//!
//! > An asynchronous interface is one that may not yield a result straightaway,
//! > and may instead indicate that the result will be available at some later
//! > time. This gives the caller the opportunity to do something else in the
//! > meantime rather than having to go to sleep until that particular operation
//! > completes. In Rust parlance, an asynchronous interface is a method that
//! > returns a `Poll`, as defined in Listing 8-1.
//!
//! > Types that implement the `Future` trait are known as _futures_ and
//! > represent values that may not be available yet. A future could represent
//! > the next time a network packet comes in, the next time the mouse cursor
//! > moves, or just the point at which some amount of time has elapsed. You
//! > can read `Future<Output = Foo>` as “a type that will produce a `Foo` in
//! > the future.”
//!
//! > In general, you should not poll a future again after it has returned
//! > `Poll::Ready`. If you do, the future is well within its rights to panic.
//! > A future that is safe to poll after it has returned `Ready` is sometimes
//! > referred to as a fused future.
//!
//! The listings here are modeled with standard-library [`Poll`] for Listing
//! 8-1 and a local [`Future`] trait for Listing 8-2. The real
//! [`std::future::Future`] trait adds `Pin` and `Context`; that is the subject
//! of *Ergonomic Futures* and *Going to Sleep*.

use std::task::Poll;

/// A synchronous operation that cannot return until its work is complete.
///
/// This models the blocking interface: `write` spins through all its waiting
/// steps before returning, so the caller cannot run anything else in between.
#[derive(Debug)]
pub struct BlockingWrite {
    label: &'static str,
    steps_remaining: usize,
}

impl BlockingWrite {
    /// Creates a write operation that needs `steps_remaining` units of waiting
    /// before it can finish.
    pub fn new(label: &'static str, steps_remaining: usize) -> Self {
        Self {
            label,
            steps_remaining,
        }
    }

    /// The blocking interface: it does not return until the operation has
    /// completed, leaving the caller no opportunity to do other work.
    pub fn write(&mut self) -> &'static str {
        while self.steps_remaining > 0 {
            self.steps_remaining -= 1;
        }
        self.label
    }
}

/// A future that resolves to `value` after `polls_until_ready` polls return
/// [`Poll::Pending`].
///
/// It remembers its progress across polls, which is what lets a nonblocking
/// interface be resumed later. It is deliberately not fused: polling it again
/// after [`Poll::Ready`] panics.
#[derive(Debug)]
pub struct Delayed<T> {
    value: Option<T>,
    polls_until_ready: usize,
}

impl<T> Delayed<T> {
    /// Creates a future that resolves to `value` after returning `Pending` on
    /// `polls_until_ready` polls.
    pub fn new(value: T, polls_until_ready: usize) -> Self {
        Self {
            value: Some(value),
            polls_until_ready,
        }
    }
}

impl<T> Future for Delayed<T> {
    type Output = T;

    fn poll(&mut self) -> Poll<Self::Output> {
        if self.polls_until_ready == 0 {
            let value = self.value.take().expect("polled after Ready");
            Poll::Ready(value)
        } else {
            self.polls_until_ready -= 1;
            Poll::Pending
        }
    }
}

/// A fused future: polling it again after it resolves is safe.
#[derive(Debug)]
pub struct FusedValue<T: Copy> {
    value: T,
}

impl<T: Copy> FusedValue<T> {
    /// Creates a fused future that always resolves to `value`.
    pub fn new(value: T) -> Self {
        Self { value }
    }
}

impl<T: Copy> Future for FusedValue<T> {
    type Output = T;

    fn poll(&mut self) -> Poll<Self::Output> {
        Poll::Ready(self.value)
    }
}

/// Listing 8-2: a simplified view of the `Future` trait.
///
/// A future has an associated `Output` type and a `poll` method that either
/// resolves with a value or says to come back later. The real
/// [`std::future::Future`] takes `Pin<&mut Self>` and a `&mut Context<'_>`;
/// this simplified form is enough to see the standardized polling interface.
pub trait Future {
    /// The value this future resolves to.
    type Output;

    /// Attempts to make progress, returning [`Poll::Ready`] with the output or
    /// [`Poll::Pending`] if it cannot make progress yet.
    fn poll(&mut self) -> Poll<Self::Output>;
}

/// An asynchronous "receive from the network" interface.
///
/// Per the book, standardization means this can be named `recv` rather than
/// `poll_recv`: it returns a future with an `Output` type instead of exposing
/// a bespoke poll method.
pub fn recv() -> impl Future<Output = &'static str> {
    Delayed::new("network packet", 2)
}

/// An asynchronous "wait for a keypress" interface.
pub fn keypress() -> impl Future<Output = &'static str> {
    Delayed::new("keypress", 1)
}

/// Listing 8-1: the core of asynchrony is `Poll<T>`, the "here you are or come
/// back later" type.
///
/// The standard library's [`std::task::Poll`] is exactly the enum from the
/// book: `Ready(T)` or `Pending`.
pub fn listing_8_1_poll_is_ready_or_pending() {
    let here_you_are: Poll<i32> = Poll::Ready(42);
    let come_back_later: Poll<i32> = Poll::Pending;

    assert_eq!(here_you_are, Poll::Ready(42));
    assert_eq!(come_back_later, Poll::Pending);
    assert!(here_you_are.is_ready());
    assert!(come_back_later.is_pending());
}

/// A synchronous interface runs one operation at a time and does not return
/// until that operation finishes.
///
/// The log shows that "next operation" cannot run until `write` has finished
/// its waiting and returned.
pub fn synchronous_interface_blocks_until_the_operation_completes() {
    let mut log = Vec::new();
    let mut disk = BlockingWrite::new("disk write", 3);

    log.push("start write");
    let finished = disk.write(); // blocks until all three waiting steps are done
    log.push(finished);
    log.push("next operation");

    assert_eq!(log, ["start write", "disk write", "next operation"]);
}

/// An asynchronous interface returns `Pending` when it cannot make progress
/// yet, remembers where it left off, and lets the caller do other work before
/// polling again.
pub fn asynchronous_interface_returns_pending_and_other_work_continues() {
    let mut disk = Delayed::new("disk write", 2);
    let mut log = Vec::new();

    loop {
        match disk.poll() {
            Poll::Ready(finished) => {
                log.push(finished);
                break;
            }
            Poll::Pending => log.push("other work"),
        }
    }

    // Two polls returned Pending (each one letting the caller do other work),
    // then the third poll remembered the accumulated progress and resolved.
    assert_eq!(log, ["other work", "other work", "disk write"]);
}

/// To wait for either the network or the keyboard, poll both in a loop until
/// one returns `Poll::Ready`—no extra threads or synchronization required.
pub fn polling_two_sources_in_a_loop_needs_no_threads() {
    let mut network = recv();
    let mut keyboard = keypress();
    let mut observed = Vec::new();

    let winner = loop {
        match keyboard.poll() {
            Poll::Ready(from_keyboard) => break from_keyboard,
            Poll::Pending => observed.push("keyboard pending"),
        }
        match network.poll() {
            Poll::Ready(from_network) => break from_network,
            Poll::Pending => observed.push("network pending"),
        }
    };

    assert_eq!(winner, "keypress");
    assert_eq!(observed, ["keyboard pending", "network pending"]);
}

/// Listing 8-2 in action: both interfaces return the same `Future` trait, so
/// a generic function can drive either one through `poll`.
pub fn listing_8_2_future_is_a_standardized_polling_interface() {
    fn resolve<F: Future>(future: &mut F) -> F::Output {
        loop {
            if let Poll::Ready(output) = future.poll() {
                return output;
            }
        }
    }

    let mut network = Delayed::new("network packet", 2);
    assert_eq!(network.poll(), Poll::Pending);
    assert_eq!(network.poll(), Poll::Pending);
    assert_eq!(network.poll(), Poll::Ready("network packet"));

    let mut keyboard: Delayed<char> = Delayed::new('k', 1);
    assert_eq!(resolve(&mut keyboard), 'k');
}

/// A fused future is safe to poll after it has returned `Ready`.
pub fn fused_future_is_safe_to_poll_after_ready() {
    let mut fused = FusedValue::new(42_u32);

    assert_eq!(fused.poll(), Poll::Ready(42));
    // Polling again is safe: the future is fused.
    assert_eq!(fused.poll(), Poll::Ready(42));
    assert_eq!(fused.poll(), Poll::Ready(42));
}

/// The other half of the note: a future that is not fused is allowed to panic
/// if polled again after it has returned `Poll::Ready`.
///
/// `Delayed` is not fused; this function polls it once past `Ready`, which
/// panics with "polled after Ready".
pub fn polling_a_resolved_one_shot_future_may_panic() {
    let mut one_shot = Delayed::new(42_u32, 0);

    assert_eq!(one_shot.poll(), Poll::Ready(42));
    let _second = one_shot.poll();
}

/// Concurrency is interleaved execution; parallelism is simultaneous
/// execution.
///
/// Modeled as scheduler ticks for two tasks that each need three steps. On a
/// single core they take turns (`_-_-_`, one task per tick); with two cores
/// they progress together (`=====`, both tasks per tick).
pub fn concurrency_interleaves_while_parallelism_runs_simultaneously() {
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Tick {
        TaskA,
        TaskB,
        Both,
    }

    fn interleaved(steps: usize) -> Vec<Tick> {
        let mut ticks = Vec::new();
        for _ in 0..steps {
            ticks.push(Tick::TaskA);
            ticks.push(Tick::TaskB);
        }
        ticks
    }

    fn simultaneous(steps: usize) -> Vec<Tick> {
        vec![Tick::Both; steps]
    }

    let concurrent = interleaved(3);
    let parallel = simultaneous(3);

    assert_eq!(
        concurrent,
        [
            Tick::TaskA,
            Tick::TaskB,
            Tick::TaskA,
            Tick::TaskB,
            Tick::TaskA,
            Tick::TaskB,
        ]
    );
    assert!(concurrent.iter().all(|tick| *tick != Tick::Both));

    assert_eq!(parallel, [Tick::Both, Tick::Both, Tick::Both]);
    assert!(parallel.len() < concurrent.len());
}

/// Multithreading gives the application concurrency: when one thread blocks,
/// the operating system can run another thread that can make progress.
///
/// The spawned thread blocks on `recv`; the current thread keeps running,
/// computes a value, sends it, and only then joins the waiter. The channel
/// message is the deterministic proof that both threads ran.
pub fn multithreading_keeps_other_threads_running_when_one_blocks() {
    use std::sync::mpsc;
    use std::thread;

    let (tx, rx) = mpsc::channel::<usize>();

    let received = thread::scope(|scope| {
        // This thread uses a synchronous, blocking interface.
        let waiter = scope.spawn(move || rx.recv().expect("the sender sends a message"));

        // The current thread is still runnable while `waiter` is blocked.
        let other_work = 6 * 7;
        tx.send(other_work).expect("the receiver is still alive");

        waiter.join().expect("the waiter thread does not panic")
    });

    assert_eq!(received, 42);
}

/// Parallelism means shared data must be safe for truly simultaneous access,
/// which is why the book says threads push you from `Rc`, `Cell`, and
/// `RefCell` to `Arc` and `Mutex`.
///
/// `Rc` is neither `Send` nor `Sync`, so it cannot even move to another
/// thread:
///
/// ```compile_fail,E0277
/// use std::rc::Rc;
///
/// fn assert_send<T: Send>() {}
/// assert_send::<Rc<u32>>();
/// ```
///
/// `Cell` and `RefCell` are `Send` but not `Sync`, so a shared reference to one
/// cannot be used from multiple threads:
///
/// ```compile_fail,E0277
/// use std::cell::Cell;
///
/// fn assert_sync<T: Sync>() {}
/// assert_sync::<Cell<u32>>();
/// ```
///
/// ```compile_fail,E0277
/// use std::cell::RefCell;
///
/// fn assert_sync<T: Sync>() {}
/// assert_sync::<RefCell<u32>>();
/// ```
///
/// `Arc<Mutex<T>>` is both `Send` and `Sync`, so it can be shared across
/// threads and combined with scoped threads to update state safely.
pub fn parallelism_moves_shared_state_to_arc_and_mutex() {
    use std::sync::{Arc, Mutex};
    use std::thread;

    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<Arc<Mutex<u32>>>();

    let counter = Arc::new(Mutex::new(0_usize));
    thread::scope(|scope| {
        for _ in 0..4 {
            let counter = Arc::clone(&counter);
            scope.spawn(move || {
                let mut count = counter.lock().expect("the mutex is not poisoned");
                *count += 1;
            });
        }
    });

    assert_eq!(*counter.lock().expect("the mutex is not poisoned"), 4);
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn listing_8_1_poll_is_ready_or_pending_runs() {
        listing_8_1_poll_is_ready_or_pending();
    }

    #[test]
    fn synchronous_interface_blocks_until_the_operation_completes_runs() {
        synchronous_interface_blocks_until_the_operation_completes();
    }

    #[test]
    fn asynchronous_interface_returns_pending_and_other_work_continues_runs() {
        asynchronous_interface_returns_pending_and_other_work_continues();
    }

    #[test]
    fn polling_two_sources_in_a_loop_needs_no_threads_runs() {
        polling_two_sources_in_a_loop_needs_no_threads();
    }

    #[test]
    fn listing_8_2_future_is_a_standardized_polling_interface_runs() {
        listing_8_2_future_is_a_standardized_polling_interface();
    }

    #[test]
    fn fused_future_is_safe_to_poll_after_ready_runs() {
        fused_future_is_safe_to_poll_after_ready();
    }

    #[test]
    #[should_panic(expected = "polled after Ready")]
    fn polling_a_resolved_one_shot_future_may_panic_runs() {
        polling_a_resolved_one_shot_future_may_panic();
    }

    #[test]
    fn concurrency_interleaves_while_parallelism_runs_simultaneously_runs() {
        concurrency_interleaves_while_parallelism_runs_simultaneously();
    }

    #[test]
    fn multithreading_keeps_other_threads_running_when_one_blocks_runs() {
        multithreading_keeps_other_threads_running_when_one_blocks();
    }

    #[test]
    fn parallelism_moves_shared_state_to_arc_and_mutex_runs() {
        parallelism_moves_shared_state_to_arc_and_mutex();
    }
}
