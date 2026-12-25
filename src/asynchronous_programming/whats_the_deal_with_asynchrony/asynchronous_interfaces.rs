//! # Asynchronous Interfaces
//!
//! > An asynchronous interface is one that may not yield a result straightaway,
//! > and may instead indicate that the result will be available at some later
//! > time. This gives the caller the opportunity to do something else in the
//! > meantime rather than having to go to sleep until that particular operation
//! > completes. In Rust parlance, an asynchronous interface is a method that
//! > returns a `Poll`, as defined in Listing 8-1.
//!
//! > These nonblocking functions allow us to easily perform multiple tasks
//! > concurrently. For example, if you want to read from either the network or
//! > the user’s keyboard, whichever has an event available first, all you have
//! > to do is poll both in a loop until one of them returns `Poll::Ready`. No
//! > need for any additional threads or synchronization!

use std::task::Poll;

use super::standardized_polling::{Delayed, Future, keypress, recv};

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

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn listing_8_1_poll_is_ready_or_pending_runs() {
        listing_8_1_poll_is_ready_or_pending();
    }

    #[test]
    fn asynchronous_interface_returns_pending_and_other_work_continues_runs() {
        asynchronous_interface_returns_pending_and_other_work_continues();
    }

    #[test]
    fn polling_two_sources_in_a_loop_needs_no_threads_runs() {
        polling_two_sources_in_a_loop_needs_no_threads();
    }

}
