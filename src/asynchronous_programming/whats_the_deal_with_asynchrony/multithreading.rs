//! # Multithreading
//!
//! > By far the most common solution to allowing concurrent execution is to
//! > use _multithreading_. ... Multithreading gives you _concurrency_—the
//! > ability to have multiple independent operations that can be executed at
//! > any one time. It’s up to the system running the application (in this case,
//! > the operating system) to choose among the threads that aren’t blocked and
//! > decide which to execute next.
//!
//! > ... concurrency means that the execution of your tasks is interleaved,
//! > whereas parallelism means that multiple tasks are executing at the same
//! > time.
//!
//! > And while parallelism is often a good thing ... it also means that your
//! > program must handle truly simultaneous access to shared data structures.
//! > This means moving from `Rc`, `Cell`, and `RefCell` to the more powerful
//! > but also slower `Arc` and `Mutex`.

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
