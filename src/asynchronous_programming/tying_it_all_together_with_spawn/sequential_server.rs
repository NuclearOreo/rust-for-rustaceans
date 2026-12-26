//! # Listing 8-14: Sequential Server
//!
//! > The top-level `server` function is essentially one big future that
//! > listens for new connections and does something when a new connection
//! > arrives. ...
//!
//! > Now, every time a new client connection comes in, the code in Listing
//! > 8-14 makes a new future (by calling `handle_client`) to handle that
//! > connection. Since the handling is itself a future, we `await` it and then
//! > move on to the next client connection.
//!
//! > The downside of this approach is that we only ever handle one connection
//! > at a time—there is no concurrency. Once the server accepts a connection,
//! > the `handle_client` function is called, and since we `await` it, we don’t
//! > go around the loop again until `handle_client`’s return future resolves.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use crate::asynchronous_programming::ergonomic_futures::manual_and_async::{Delay, drive};

/// The error type returned by the modeled server operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ServerError;

/// The local `Result` alias used to mirror the book's signatures.
pub type Result<T> = std::result::Result<T, ServerError>;

/// An event log recording `(client, phase)` pairs such as `("A", "start")`.
pub type EventLog = Arc<Mutex<Vec<(&'static str, &'static str)>>>;

/// A modeled client connection.
pub struct TcpStream {
    name: &'static str,
    work_polls: usize,
    log: EventLog,
}

impl TcpStream {
    /// Creates a client connection that logs `start`/`done` around a future
    /// that is pending for `work_polls` polls.
    pub fn new(name: &'static str, work_polls: usize, log: EventLog) -> Self {
        Self {
            name,
            work_polls,
            log,
        }
    }

    fn log(&self, phase: &'static str) {
        self.log
            .lock()
            .expect("event log lock poisoned")
            .push((self.name, phase));
    }
}

/// A modeled listener that accepts connections one at a time.
pub struct TcpListener {
    streams: Mutex<VecDeque<TcpStream>>,
    accept_polls: usize,
}

impl TcpListener {
    /// Creates a listener over `streams`; each async `accept` is pending for
    /// `accept_polls` polls before popping the next connection.
    pub fn new(streams: impl IntoIterator<Item = TcpStream>, accept_polls: usize) -> Self {
        Self {
            streams: Mutex::new(streams.into_iter().collect()),
            accept_polls,
        }
    }

    /// Accepts the next connection, returning `None` when no connections remain.
    pub async fn accept(&self) -> Result<Option<TcpStream>> {
        Delay::new(self.accept_polls).await;
        Ok(self
            .streams
            .lock()
            .expect("listener lock poisoned")
            .pop_front())
    }

    /// Nonblocking accept used by Listing 8-15's manual executor.
    pub fn try_accept(&self) -> Result<Option<TcpStream>> {
        Ok(self
            .streams
            .lock()
            .expect("listener lock poisoned")
            .pop_front())
    }

    /// Returns whether no unaccepted connections remain.
    pub fn is_empty(&self) -> bool {
        self.streams
            .lock()
            .expect("listener lock poisoned")
            .is_empty()
    }
}

/// Interacts with a client over `stream`; modeled as an async operation that
/// yields for `work_polls` polls.
pub async fn handle_client(stream: TcpStream) -> Result<()> {
    stream.log("start");
    Delay::new(stream.work_polls).await;
    stream.log("done");
    Ok(())
}

/// Listing 8-14: handle connections sequentially.
pub async fn server(socket: TcpListener) -> Result<()> {
    while let Some(stream) = socket.accept().await? {
        handle_client(stream).await?;
    }
    Ok(())
}

/// Listing 8-14 in action: the second client does not start until the first
/// client's `handle_client` future has resolved.
pub fn listing_8_14_sequential_server_handles_one_client_at_a_time() {
    let log = Arc::new(Mutex::new(Vec::new()));
    let listener = TcpListener::new(
        [
            TcpStream::new("A", 2, Arc::clone(&log)),
            TcpStream::new("B", 2, Arc::clone(&log)),
        ],
        1,
    );

    let (result, _polls) = drive(server(listener));

    assert!(result.is_ok());
    assert_eq!(
        *log.lock().expect("event log lock poisoned"),
        [("A", "start"), ("A", "done"), ("B", "start"), ("B", "done")]
    );
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn listing_8_14_sequential_server_handles_one_client_at_a_time_runs() {
        listing_8_14_sequential_server_handles_one_client_at_a_time();
    }
}
