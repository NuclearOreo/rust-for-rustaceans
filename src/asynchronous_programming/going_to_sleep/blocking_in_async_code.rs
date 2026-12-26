//! # Blocking in Async Code
//!
//! > You must be careful about calling synchronous code from asynchronous code,
//! > since any time an executor thread spends executing the current task is
//! > time it’s _not_ spending running other tasks. If a task occupies the
//! > current thread for a prolonged period of time without yielding back to
//! > the executor ... other tasks the current executor thread is responsible
//! > for won’t get to run during that time.
//!
//! > Some multithreaded executors implement _work-stealing_ techniques, where
//! > idle executor threads steal tasks from busy executor threads, but this is
//! > more of a mitigation than a solution.
//!
//! > In general, you should be very careful with executing compute-intensive
//! > operations or calling functions that could block in an asynchronous
//! > context. Such operations should either be converted to asynchronous
//! > operations where possible or executed on dedicated threads that then
//! > communicate using a primitive that does support asynchrony, like a
//! > channel.
//!
//! > A good rule of thumb is that no future should be able to run for more than
//! > 1 ms without returning `Poll::Pending`.
//!
//! The scheduler here is deterministic rather than time-based: a blocking task
//! completes all its work in one `poll`, while a yielding task returns
//! `Pending` after each step and wakes itself back into the runnable queue.

use std::future::Future as StdFuture;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll};

use super::poll_contract::channel;
use super::waking_up::{TaskQueue, WakeCounter, poll_with};

/// A task that either does all its work in one poll (blocking) or yields after
/// every step.
struct CooperativeTask {
    label: &'static str,
    steps_remaining: usize,
    yield_after_each_step: bool,
    trace: Arc<Mutex<Vec<&'static str>>>,
}

impl StdFuture for CooperativeTask {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        let this = self.get_mut();
        this.trace
            .lock()
            .expect("trace lock poisoned")
            .push(this.label);

        if this.yield_after_each_step {
            if this.steps_remaining <= 1 {
                this.steps_remaining = 0;
                Poll::Ready(())
            } else {
                this.steps_remaining -= 1;
                // Voluntarily yield: re-mark this task runnable for a later turn.
                cx.waker().wake_by_ref();
                Poll::Pending
            }
        } else {
            // A blocking computation does all its work before returning to the
            // executor, so no other task on this executor thread runs in between.
            this.steps_remaining = 0;
            Poll::Ready(())
        }
    }
}

/// A long-running poll starves the other task on the same executor thread; a
/// task that yields periodically lets the other one make progress in between.
pub fn blocking_poll_starves_peer_while_yielding_task_shares_the_thread() {
    fn run(blocking_task_yields: bool) -> Vec<&'static str> {
        let queue = TaskQueue::new(2);
        let wakers: Vec<_> = (0..2).map(|id| queue.waker(id)).collect();
        let trace = Arc::new(Mutex::new(Vec::new()));
        let mut tasks = [
            CooperativeTask {
                label: "blocking",
                steps_remaining: 3,
                yield_after_each_step: blocking_task_yields,
                trace: Arc::clone(&trace),
            },
            CooperativeTask {
                label: "yielding",
                steps_remaining: 3,
                yield_after_each_step: true,
                trace: Arc::clone(&trace),
            },
        ];

        wakers[0].wake_by_ref();
        wakers[1].wake_by_ref();
        while let Some(id) = queue.pop() {
            let _ = poll_with(&mut tasks[id], &wakers[id]);
        }

        trace.lock().expect("trace lock poisoned").clone()
    }

    // The blocking task finishes all three steps in one poll before the peer
    // gets its first turn; the peer then yields to itself until it finishes.
    assert_eq!(run(false), ["blocking", "yielding", "yielding", "yielding"]);

    // When both yield after each step, the executor alternates between them.
    assert_eq!(
        run(true),
        [
            "blocking", "yielding", "blocking", "yielding", "blocking", "yielding"
        ]
    );
}

/// Blocking work can be moved to a dedicated thread that communicates back
/// through an asynchronous channel; the channel wake marks the waiting task
/// runnable without occupying the executor thread while the work is blocked.
pub fn blocking_work_runs_on_a_thread_and_wakes_through_a_channel() {
    use std::sync::mpsc;

    let (tx, rx) = channel::<u32>();
    let counter = WakeCounter::new();
    let waker = counter.waker();
    let mut recv = rx.recv();

    // The worker is a dedicated thread waiting on a gate, representing a
    // blocking operation that must not run on the executor thread.
    let (gate_tx, gate_rx) = mpsc::channel::<()>();
    let worker = std::thread::spawn(move || {
        gate_rx.recv().expect("the gate is opened");
        tx.send(77);
    });

    // The executor polls; the leaf receiver stores its waker and returns
    // Pending, so the executor thread is free while the worker is blocked.
    assert_eq!(poll_with(&mut recv, &waker), Poll::Pending);
    assert_eq!(counter.wakes(), 0);

    // Let the worker finish its blocking wait and send on the channel. The
    // channel leaf takes the stored waker and wakes the waiting task.
    gate_tx.send(()).expect("the worker is waiting on the gate");
    worker.join().expect("the worker does not panic");
    assert_eq!(counter.wakes(), 1);

    assert_eq!(poll_with(&mut recv, &waker), Poll::Ready(77));
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn blocking_poll_starves_peer_while_yielding_task_shares_the_thread_runs() {
        blocking_poll_starves_peer_while_yielding_task_shares_the_thread();
    }

    #[test]
    fn blocking_work_runs_on_a_thread_and_wakes_through_a_channel_runs() {
        blocking_work_runs_on_a_thread_and_wakes_through_a_channel();
    }
}
