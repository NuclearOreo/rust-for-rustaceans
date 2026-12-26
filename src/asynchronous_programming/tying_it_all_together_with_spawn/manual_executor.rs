//! # Listing 8-15: Manual Executor
//!
//! > We could improve on this by keeping a set of all the client futures and
//! > having the loop in which the server accepts new connections also check
//! > all the client futures to see if any can make progress. Listing 8-15
//! > shows what that might look like.
//!
//! > This at least handles many connections concurrently, but it’s quite
//! > convoluted. It’s also not very efficient because the code now busy-loops,
//! > switching between handling the connections we already have and accepting
//! > new ones. And it has to check each connection each time, since it won’t
//! > know which ones can make progress (if any). It also can’t `await` at any
//! > point, since that would prevent the other futures from making progress.
//!
//! > Another downside of sticking with just the one task for the server that
//! > internally contains the futures for all of the client connections is that
//! > the server ends up being single-threaded.

use std::future::Future as StdFuture;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};

use crate::asynchronous_programming::ergonomic_futures::manual_and_async::drive;

use super::sequential_server::{Result, TcpListener, TcpStream, handle_client};

type ClientFuture = Pin<Box<dyn StdFuture<Output = Result<()>> + Send>>;

fn poll_client_futures(clients: &mut Vec<ClientFuture>) -> Result<()> {
    let waker = Waker::noop();
    let mut cx = Context::from_waker(waker);
    let mut index = 0;
    while index < clients.len() {
        match clients[index].as_mut().poll(&mut cx) {
            Poll::Ready(result) => {
                result?;
                drop(clients.remove(index));
            }
            Poll::Pending => index += 1,
        }
    }
    Ok(())
}

/// Listing 8-15: handle connections with a manual executor loop.
///
/// The book's loop runs forever; this model stops once there are no clients or
/// unaccepted connections left so the demo can assert on the resulting log.
pub async fn server(socket: TcpListener) -> Result<()> {
    let mut clients = Vec::new();
    loop {
        poll_client_futures(&mut clients)?;
        if let Some(stream) = socket.try_accept()? {
            clients.push(Box::pin(handle_client(stream)));
        }
        if clients.is_empty() && socket.is_empty() {
            break;
        }
    }
    Ok(())
}

/// Listing 8-15 in action: clients overlap (both start before either finishes),
/// so this handles many connections concurrently—but by busy-polling every
/// client in the loop.
pub fn listing_8_15_manual_executor_overlaps_clients_with_a_busy_loop() {
    let log = Arc::new(Mutex::new(Vec::new()));
    let listener = TcpListener::new(
        [
            TcpStream::new("A", 3, Arc::clone(&log)),
            TcpStream::new("B", 3, Arc::clone(&log)),
        ],
        1,
    );

    let (result, _polls) = drive(server(listener));

    assert!(result.is_ok());
    let events = log.lock().expect("event log lock poisoned").clone();
    assert_eq!(
        events,
        [("A", "start"), ("B", "start"), ("A", "done"), ("B", "done")]
    );
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn listing_8_15_manual_executor_overlaps_clients_with_a_busy_loop_runs() {
        listing_8_15_manual_executor_overlaps_clients_with_a_busy_loop();
    }
}
