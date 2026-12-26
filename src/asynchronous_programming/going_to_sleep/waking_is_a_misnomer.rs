//! # Waking Is a Misnomer
//!
//! > The reality is that `Waker::wake` is a bit of a misnomer—in reality, it
//! > signals that a particular future is _runnable_. That is, it tells the
//! > executor that it should make sure to poll this particular future when it
//! > gets around to it rather than go to sleep again, since this future can
//! > make progress.
//!
//! > It is important for the executor to know which futures are runnable for
//! > two reasons. First, it needs to know when it can stop polling a future and
//! > go to sleep; it’s not sufficient to just poll each future until it returns
//! > `Poll::Pending`, since polling a later future might make it possible to
//! > progress an earlier future. Consider the case where two futures bounce
//! > messages back and forth on channels to one another.
//!
//! > Second, knowing which futures are runnable lets the executor avoid polling
//! > futures unnecessarily. If an executor manages thousands of pending
//! > futures, it shouldn’t poll all of them just because an event made one of
//! > them runnable.

use std::future::Future as StdFuture;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};

use super::waking_up::{TaskQueue, poll_with};

/// Waking one task marks only that task runnable; the other 999 pending tasks
/// are not polled just because one task can make progress.
pub fn wake_marks_only_the_signalled_task_runnable() {
    struct CountingTask {
        id: usize,
        ready: bool,
        polls: Arc<Mutex<Vec<usize>>>,
    }

    impl StdFuture for CountingTask {
        type Output = ();

        fn poll(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<()> {
            let this = self.get_mut();
            this.polls
                .lock()
                .expect("poll log lock poisoned")
                .push(this.id);
            if this.ready {
                Poll::Ready(())
            } else {
                Poll::Pending
            }
        }
    }

    const TASKS: usize = 1000;
    let queue = TaskQueue::new(TASKS);
    let wakers: Vec<Waker> = (0..TASKS).map(|id| queue.waker(id)).collect();
    let polls = Arc::new(Mutex::new(Vec::new()));
    let mut tasks: Vec<CountingTask> = (0..TASKS)
        .map(|id| CountingTask {
            id,
            ready: false,
            polls: Arc::clone(&polls),
        })
        .collect();

    // Poll every task once; all return Pending and none is runnable afterward.
    for waker in &wakers {
        waker.wake_by_ref();
    }
    let mut initial_polls = 0;
    while let Some(id) = queue.pop() {
        initial_polls += 1;
        assert_eq!(poll_with(&mut tasks[id], &wakers[id]), Poll::Pending);
    }
    assert_eq!(initial_polls, TASKS);
    assert_eq!(polls.lock().expect("poll log lock poisoned").len(), TASKS);
    assert!(queue.is_empty());
    polls.lock().expect("poll log lock poisoned").clear();

    // One event marks only task 500 runnable.
    tasks[500].ready = true;
    wakers[500].wake_by_ref();
    let id = queue.pop().expect("task 500 is runnable");
    assert_eq!(id, 500);
    assert!(poll_with(&mut tasks[id], &wakers[id]).is_ready());
    assert_eq!(*polls.lock().expect("poll log lock poisoned"), [500]);
    assert!(queue.is_empty());
}

/// Two futures that bounce messages back and forth keep each other runnable,
/// so the executor must not go to sleep while either can still make progress.
pub fn bouncing_futures_keep_the_executor_awake() {
    struct Bouncer {
        id: usize,
        steps_left: usize,
        partner: Waker,
        done: Arc<Mutex<[bool; 2]>>,
    }

    impl StdFuture for Bouncer {
        type Output = ();

        fn poll(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<()> {
            let this = self.get_mut();
            let (finished, partner_done) = {
                let mut done = this.done.lock().expect("done lock poisoned");
                assert!(!done[this.id], "polled after Ready");
                if this.steps_left == 0 {
                    done[this.id] = true;
                    (true, done[1 - this.id])
                } else {
                    this.steps_left -= 1;
                    (false, done[1 - this.id])
                }
            };

            if finished {
                if !partner_done {
                    this.partner.wake_by_ref();
                }
                Poll::Ready(())
            } else {
                // Polling one future makes the other one runnable.
                this.partner.wake_by_ref();
                Poll::Pending
            }
        }
    }

    let queue = TaskQueue::new(2);
    let waker0 = queue.waker(0);
    let waker1 = queue.waker(1);
    let done = Arc::new(Mutex::new([false, false]));
    let mut tasks = [
        Bouncer {
            id: 0,
            steps_left: 2,
            partner: waker1.clone(),
            done: Arc::clone(&done),
        },
        Bouncer {
            id: 1,
            steps_left: 2,
            partner: waker0.clone(),
            done: Arc::clone(&done),
        },
    ];

    waker0.wake_by_ref();
    waker1.wake_by_ref();
    let mut poll_order = Vec::new();
    while let Some(id) = queue.pop() {
        poll_order.push(id);
        assert!(
            poll_order.len() <= 16,
            "executor should never need to poll forever"
        );
        let waker = if id == 0 { &waker0 } else { &waker1 };
        let _ = poll_with(&mut tasks[id], waker);
    }

    assert_eq!(poll_order, [0, 1, 0, 1, 0, 1]);
    assert_eq!(*done.lock().expect("done lock poisoned"), [true, true]);
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn wake_marks_only_the_signalled_task_runnable_runs() {
        wake_marks_only_the_signalled_task_runnable();
    }

    #[test]
    fn bouncing_futures_keep_the_executor_awake_runs() {
        bouncing_futures_keep_the_executor_awake();
    }
}
