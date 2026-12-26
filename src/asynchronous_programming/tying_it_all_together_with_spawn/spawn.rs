//! # Listing 8-16: Spawning Futures
//!
//! > The solution is to make each client future its own task and leave it to
//! > the executor to multiplex among all the tasks. Which, you guessed it, you
//! > do by spawning the future. The executor will continue to block on the
//! > server future, but if it cannot make progress on that future, it will use
//! > its execution machinery to make progress on the other tasks in the
//! > meantime behind the scenes. And best of all, if the executor is
//! > multithreaded and your client futures are `Send`, it can run them in
//! > parallel since it can hold `&mut` s to the separate tasks concurrently.
//!
//! > When you spawn a future and thus make it a task, it’s sort of like
//! > spawning a thread. The future continues running in the background and is
//! > multiplexed concurrently with any other tasks given to the executor.
//! > However, unlike a spawned thread, spawned tasks still depend on being
//! > polled by the executor. If the executor stops running, either because you
//! > drop it or because your code no longer runs the executor’s code, those
//! > spawned tasks will stop making progress.

use std::collections::VecDeque;
use std::future::Future as StdFuture;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};

use crate::asynchronous_programming::ergonomic_futures::manual_and_async::drive;

use super::sequential_server::{Result, TcpListener, TcpStream, handle_client};

type SpawnedFuture = Pin<Box<dyn StdFuture<Output = Result<()>> + Send>>;

/// A spawner owned by the model executor: `spawn` queues a new task for the
/// executor to poll alongside the server task.
#[derive(Clone, Default)]
pub struct Spawner {
    spawned: Arc<Mutex<VecDeque<SpawnedFuture>>>,
}

impl Spawner {
    /// Creates an empty spawn queue.
    pub fn new() -> Self {
        Self::default()
    }

    /// Spawns `future` as its own task.
    ///
    /// In Listing 8-16 this is the executor-provided `spawn(...)` call; here it
    /// is a method on the executor handle so there is no global state.
    pub fn spawn<F>(&self, future: F)
    where
        F: StdFuture<Output = Result<()>> + Send + 'static,
    {
        self.spawned
            .lock()
            .expect("spawn queue lock poisoned")
            .push_back(Box::pin(future));
    }

    fn take_spawned(&self) -> Vec<SpawnedFuture> {
        self.spawned
            .lock()
            .expect("spawn queue lock poisoned")
            .drain(..)
            .collect()
    }

    /// Returns how many newly spawned tasks have not been picked up yet.
    pub fn pending(&self) -> usize {
        self.spawned
            .lock()
            .expect("spawn queue lock poisoned")
            .len()
    }
}

/// Listing 8-16: spawn each client as its own task while the server keeps
/// accepting new connections.
pub async fn server(socket: TcpListener, spawner: Spawner) -> Result<()> {
    while let Some(stream) = socket.accept().await? {
        spawner.spawn(handle_client(stream));
    }
    Ok(())
}

/// A deterministic model executor that polls the root task and spawned tasks
/// in round-robin order.
pub struct MiniExecutor {
    root: Option<SpawnedFuture>,
    tasks: Vec<SpawnedFuture>,
    spawner: Spawner,
    rounds: usize,
}

impl MiniExecutor {
    /// Creates an executor whose root task is `root`.
    pub fn new<F>(root: F, spawner: Spawner) -> Self
    where
        F: StdFuture<Output = Result<()>> + Send + 'static,
    {
        Self {
            root: Some(Box::pin(root)),
            tasks: Vec::new(),
            spawner,
            rounds: 0,
        }
    }

    fn poll_round(&mut self) -> Result<()> {
        let waker = Waker::noop();
        let mut cx = Context::from_waker(waker);

        if let Some(root) = self.root.as_mut() {
            match root.as_mut().poll(&mut cx) {
                Poll::Ready(result) => {
                    result?;
                    self.root = None;
                }
                Poll::Pending => {}
            }
        }

        self.tasks.extend(self.spawner.take_spawned());

        let mut index = 0;
        while index < self.tasks.len() {
            match self.tasks[index].as_mut().poll(&mut cx) {
                Poll::Ready(result) => {
                    result?;
                    drop(self.tasks.remove(index));
                }
                Poll::Pending => index += 1,
            }
        }

        self.tasks.extend(self.spawner.take_spawned());
        self.rounds += 1;
        Ok(())
    }

    fn assert_not_stuck(&self) {
        assert!(self.rounds < 1000, "executor exceeded the poll budget");
    }

    /// Runs rounds until the root task resolves, then stops.
    ///
    /// This models an executor that returns control to its caller when the
    /// main future resolves; spawned tasks remaining behind are no longer
    /// polled unless the executor is resumed.
    pub fn run_until_root_finished(&mut self) -> Result<usize> {
        while self.root.is_some() {
            self.poll_round()?;
            self.assert_not_stuck();
        }
        Ok(self.rounds)
    }

    /// Runs rounds until the root and all spawned tasks finish.
    pub fn run_to_completion(&mut self) -> Result<usize> {
        while self.root.is_some() || !self.tasks.is_empty() || self.spawner.pending() > 0 {
            self.poll_round()?;
            self.assert_not_stuck();
        }
        Ok(self.rounds)
    }

    /// Resumes polling the remaining spawned tasks after the root finished.
    pub fn resume_spawned(&mut self) -> Result<usize> {
        while !self.tasks.is_empty() || self.spawner.pending() > 0 {
            self.poll_round()?;
            self.assert_not_stuck();
        }
        Ok(self.rounds)
    }

    /// Returns whether the root task has resolved.
    pub fn root_finished(&self) -> bool {
        self.root.is_none()
    }

    /// Returns how many spawned tasks are still pending.
    pub fn tasks_pending(&self) -> usize {
        self.tasks.len() + self.spawner.pending()
    }
}

/// Listing 8-16 in action: the server spawns each client connection instead of
/// awaiting it, so client tasks overlap and remain runnable while the server
/// continues to accept connections.
pub fn listing_8_16_spawn_runs_clients_as_separate_concurrent_tasks() {
    let log = Arc::new(Mutex::new(Vec::new()));
    let listener = TcpListener::new(
        [
            TcpStream::new("A", 4, Arc::clone(&log)),
            TcpStream::new("B", 4, Arc::clone(&log)),
        ],
        1,
    );
    let spawner = Spawner::new();
    let mut executor = MiniExecutor::new(server(listener, spawner.clone()), spawner);

    let rounds = executor
        .run_to_completion()
        .expect("server and client tasks succeed");
    assert!(rounds > 0);

    let events = log.lock().expect("event log lock poisoned").clone();
    let last_start = events
        .iter()
        .rposition(|(_, phase)| *phase == "start")
        .expect("clients started");
    let first_done = events
        .iter()
        .position(|(_, phase)| *phase == "done")
        .expect("clients finished");
    assert!(
        last_start < first_done,
        "spawned clients should overlap, got {events:?}"
    );
    assert!(events.contains(&("A", "done")));
    assert!(events.contains(&("B", "done")));
}

/// Spawned tasks still depend on the executor polling them: if the executor
/// stops when the root task finishes, pending client tasks freeze mid-flight
/// until the executor runs again.
pub fn spawned_tasks_stop_when_the_executor_stops() {
    let log = Arc::new(Mutex::new(Vec::new()));
    let listener = TcpListener::new(
        [
            TcpStream::new("A", 8, Arc::clone(&log)),
            TcpStream::new("B", 8, Arc::clone(&log)),
        ],
        1,
    );
    let spawner = Spawner::new();
    let mut executor = MiniExecutor::new(server(listener, spawner.clone()), spawner);

    executor
        .run_until_root_finished()
        .expect("the server task succeeds");
    assert!(executor.root_finished());
    assert!(executor.tasks_pending() > 0);

    let stopped_events = log.lock().expect("event log lock poisoned").clone();
    assert!(
        !stopped_events.iter().any(|(_, phase)| *phase == "done"),
        "clients should still be pending when the root finishes"
    );

    // While the executor is stopped, nothing polls the spawned tasks, so no
    // further events appear. Resuming the executor lets them finish.
    assert_eq!(
        *log.lock().expect("event log lock poisoned"),
        stopped_events
    );

    executor
        .resume_spawned()
        .expect("client tasks succeed after resuming");
    let events = log.lock().expect("event log lock poisoned").clone();
    assert!(events.contains(&("A", "done")));
    assert!(events.contains(&("B", "done")));
}

/// A client future is `Send`, so a multithreaded executor can hold `&mut`s to
/// separate tasks concurrently and run them in parallel.
pub fn client_futures_are_send_for_multithreaded_executors() {
    let log = Arc::new(Mutex::new(Vec::new()));
    let listener = TcpListener::new([TcpStream::new("A", 1, Arc::clone(&log))], 0);
    let stream = listener
        .try_accept()
        .expect("accept succeeds")
        .expect("one client");

    let future = handle_client(stream);
    fn assert_send<T: Send>(_: &T) {}
    assert_send(&future);

    let (result, _polls) = std::thread::scope(|scope| {
        scope
            .spawn(move || drive(future))
            .join()
            .expect("client worker thread does not panic")
    });
    assert!(result.is_ok());
    assert_eq!(
        *log.lock().expect("event log lock poisoned"),
        [("A", "start"), ("A", "done")]
    );
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn listing_8_16_spawn_runs_clients_as_separate_concurrent_tasks_runs() {
        listing_8_16_spawn_runs_clients_as_separate_concurrent_tasks();
    }

    #[test]
    fn spawned_tasks_stop_when_the_executor_stops_runs() {
        spawned_tasks_stop_when_the_executor_stops();
    }

    #[test]
    fn client_futures_are_send_for_multithreaded_executors_runs() {
        client_futures_are_send_for_multithreaded_executors();
    }
}
