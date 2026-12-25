//! # Standardized Polling
//!
//! > To get to a world where every library can be used in a nonblocking
//! > fashion, we could have every library author cook up their own `poll`
//! > methods, all with slightly different names, signatures, and return
//! > types—but that would quickly get unwieldy. Instead, in Rust, polling is
//! > standardized through the `Future` trait. A simplified version of `Future`
//! > is shown in Listing 8-2 (we’ll get back to the real one later in this
//! > chapter).
//!
//! > Types that implement the `Future` trait are known as _futures_ and
//! > represent values that may not be available yet. ... You can read
//! > `Future<Output = Foo>` as “a type that will produce a `Foo` in the
//! > future.”
//!
//! > In general, you should not poll a future again after it has returned
//! > `Poll::Ready`. If you do, the future is well within its rights to panic.
//! > A future that is safe to poll after it has returned `Ready` is sometimes
//! > referred to as a fused future.

use std::task::Poll;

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

#[cfg(test)]
mod test {
    use super::*;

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

}
