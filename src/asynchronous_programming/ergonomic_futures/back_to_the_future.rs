//! # Back to the Future
//!
//! > What we’ve run into here is a case of a _self-referential_ data structure:
//! > one that holds both data and references to that data.
//!
//! > We now have our pinned future, and we know what that means. But you may
//! > have noticed that none of this important pinning stuff shows up in most
//! > asynchronous code you write with `async` and `await`. And that’s because
//! > the compiler hides it from you.
//!
//! > ... the main new addition is the call to `Pin::new_unchecked`. That call
//! > is safe because for the containing async block to be polled, it must
//! > already be pinned due to the signature of `Future::poll`.

use std::cell::Cell;
use std::future::Future as StdFuture;
use std::marker::PhantomPinned;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

use super::manual_and_async::{Delay, drive};

/// A `!Unpin` future whose progress is stored in a `Cell`, so it can be polled
/// through `Pin<&mut Self>` using only shared access and no unsafe code.
pub struct PinnedOnce {
    done: Cell<bool>,
    output: u32,
    _pin: PhantomPinned,
}

impl PinnedOnce {
    /// Creates a future that returns `Pending` once and then `Ready(output)`.
    pub fn new(output: u32) -> Self {
        Self {
            done: Cell::new(false),
            output,
            _pin: PhantomPinned,
        }
    }
}

impl StdFuture for PinnedOnce {
    type Output = u32;

    fn poll(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<u32> {
        if self.done.replace(true) {
            Poll::Ready(self.output)
        } else {
            Poll::Pending
        }
    }
}

/// Listing 8-7 and Listing 8-12: futures that hold references to their own
/// locals across an `await` are self-referential and therefore `!Unpin`, so
/// moving them after polling would invalidate those internal references.
///
/// The compiler marks such an async future `!Unpin`; an attempt to require
/// `Unpin` is rejected:
///
/// ```compile_fail,E0277
/// fn assert_unpin<T: Unpin>(_: T) {}
///
/// async fn borrows_across_await() {
///     let mut value = 0;
///     let reference = &mut value;
///     std::future::ready(()).await;
///     *reference += 1;
/// }
///
/// assert_unpin(borrows_across_await());
/// ```
///
/// `Box::pin` safely pins the future on the heap, and `.await` hides the
/// pinning entirely. Listing 8-12's desugaring matches the awaited expression
/// into a local `pinned`, then calls
/// `Pin::new_unchecked(&mut pinned).poll()` inside the enclosing generator;
/// that is safe because the containing generator is already pinned and
/// `pinned` cannot be accessed except through that pin.
pub fn listing_8_12_await_pins_the_awaited_future_for_you() {
    async fn borrows_across_await() -> i32 {
        let mut value = 41;
        let reference = &mut value;
        Delay::new(1).await;
        *reference += 1;
        value
    }

    let (value, polls) = drive(borrows_across_await());
    assert_eq!(value, 42);
    assert_eq!(polls, 2);

    // `PinnedOnce` is !Unpin; `Box::pin` + `as_mut` polls it directly.
    let mut pinned = Box::pin(PinnedOnce::new(99));
    let waker = Waker::noop();
    let mut cx = Context::from_waker(waker);
    assert_eq!(pinned.as_mut().poll(&mut cx), Poll::Pending);
    assert_eq!(pinned.as_mut().poll(&mut cx), Poll::Ready(99));

    // An `async fn` can await the `!Unpin` future without any explicit Pin or
    // unsafe: the compiler pins the awaited expression inside its generator.
    async fn awaits_not_unpin() -> u32 {
        PinnedOnce::new(123).await
    }

    let (output, polls) = drive(awaits_not_unpin());
    assert_eq!(output, 123);
    assert_eq!(polls, 2);
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn listing_8_12_await_pins_the_awaited_future_for_you_runs() {
        listing_8_12_await_pins_the_awaited_future_for_you();
    }

}
