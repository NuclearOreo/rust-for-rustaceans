//! # Pin and Unpin
//!
//! > The (ingenious) solution for supporting self-referential data structures
//! > in Rust comes in the form of the `Pin` type and the `Unpin` trait. Very
//! > briefly, `Pin` is a wrapper type that prevents the wrapped type from being
//! > (safely) moved, and `Unpin` is a marker trait that says the implementing
//! > type _can_ be removed safely from a `Pin`.
//!
//! > `Pin`’s primary goal is to make sure that once you place a `T` behind a
//! > `Pin`, that `T` won’t move, as doing so might invalidate self-references
//! > stored in the `T`.
//!
//! > `Unpin` is an auto-trait, like `Send` and `Sync`, and so is
//! > auto-implemented by the compiler for any type that contains only `Unpin`
//! > members. Only types that explicitly opt out of `Unpin` (like generators)
//! > and types that contain those types are `!Unpin`.
//!
//! > The `Box` type unconditionally implements `Unpin` for any `T`, even if
//! > that `T` is not `Unpin`. ... if you move a `Box<T>`, you do not move the
//! > `T`.
//!
//! This module also covers Listing 8-11's stack-pinning macro; stable Rust now
//! provides `std::pin::pin!` as its safe successor.

use std::marker::PhantomPinned;
use std::pin::Pin;
use std::rc::Rc;
use std::task::Poll;

// Listing 8-11: pinning to the stack, with shadowing so the unpinned binding
// cannot be reached again after the pin is created. `Pin` is unqualified
// because type names in declarative macros resolve at the call site (types are
// not hygienic, Chapter 7); callers must have `Pin` in scope.
//
// This macro is exported so its `E0382` guard can be verified by a doctest
// compiled as a separate crate.
#[macro_export]
macro_rules! pin_mut {
    ($var:ident) => {
        let mut $var = $var;
        let mut $var = unsafe { Pin::new_unchecked(&mut $var) };
    };
}

/// A `!Unpin` type, used to exercise the heap, `PhantomPinned`, and stack
/// pinning APIs.
///
/// It is not a future: `Pin` is not tied to the `Future` trait.
#[derive(Debug)]
pub struct NotUnpin {
    /// A readable value that survives a pinned move and `Pin::set`.
    pub value: u32,
    _pin: PhantomPinned,
}

impl NotUnpin {
    /// Creates a value that opts out of `Unpin`.
    pub fn new(value: u32) -> Self {
        Self {
            value,
            _pin: PhantomPinned,
        }
    }
}

/// Listing 8-8: a less simplified view of the `Future` trait, whose `poll`
/// takes `Pin<&mut Self>`.
///
/// This is not yet the final trait — [`std::future::Future`] also takes a
/// `&mut Context<'_>` — but the `Pin` requirement is the part that permits
/// self-references inside a future.
pub trait Future {
    /// The value this future resolves to.
    type Output;

    /// Polls the future through a pinned mutable reference.
    fn poll(self: Pin<&mut Self>) -> Poll<Self::Output>;
}

/// An `Unpin` future used to exercise Listing 8-8's `Pin`-based trait.
#[derive(Debug)]
pub struct ReadyAfter {
    output: u32,
    polls_remaining: usize,
}

impl ReadyAfter {
    /// Creates a future that resolves to `output` after `polls_remaining`
    /// pending polls.
    pub fn new(output: u32, polls_remaining: usize) -> Self {
        Self {
            output,
            polls_remaining,
        }
    }
}

impl Future for ReadyAfter {
    type Output = u32;

    fn poll(self: Pin<&mut Self>) -> Poll<u32> {
        // `ReadyAfter` is `Unpin`, so `Pin::get_mut` is safe.
        let this = self.get_mut();
        if this.polls_remaining == 0 {
            Poll::Ready(this.output)
        } else {
            this.polls_remaining -= 1;
            Poll::Pending
        }
    }
}

/// Listing 8-8 in action: polling takes a `Pin<&mut Self>`.
///
/// Because [`ReadyAfter`] is `Unpin`, `Pin::new` is safe (Listing 8-10).
pub fn listing_8_8_future_poll_takes_pin_of_self() {
    let mut future = ReadyAfter::new(42, 1);

    assert_eq!(Pin::new(&mut future).poll(), Poll::Pending);
    assert_eq!(Pin::new(&mut future).poll(), Poll::Ready(42));
}

/// Listing 8-9: `Pin<P>` wraps a pointer type `P: Deref`, so a pinned value is
/// written `Pin<Box<T>>`, `Pin<&mut T>`, or `Pin<Rc<T>>`; moving the `Pin` of a
/// heap pointer does not move the target.
///
/// `Pin::new_unchecked` is unsafe because the caller must promise the target
/// will not move again (and that the pointer's `Deref`/`DerefMut`/`Drop` do
/// not move it behind `&mut self`). Calling it without an `unsafe` block is
/// rejected:
///
/// ```compile_fail,E0133
/// use std::pin::Pin;
///
/// let mut value = 0;
/// let _pinned = Pin::new_unchecked(&mut value);
/// ```
///
/// `Pin<P>` always implements `Deref<Target = P::Target>`, which is safe:
/// a shared reference admits no safe way to move the target.
pub fn listing_8_9_pin_wraps_a_pointer_and_derefs_to_the_target() {
    let mut value = 7_u32;
    {
        let borrowed: Pin<&mut u32> = Pin::new(&mut value);
        assert_eq!(*borrowed, 7);
        assert_eq!(*borrowed + 1, 8);
    }

    let boxed: Pin<Box<u32>> = Box::pin(8_u32);
    assert_eq!(*boxed, 8);

    let shared: Pin<Rc<u32>> = Pin::new(Rc::new(9_u32));
    assert_eq!(*shared, 9);
}

/// Listing 8-10: for `Unpin` target types, `Pin` exposes the safe `new`,
/// `DerefMut`, and `into_inner`, because an `Unpin` type has declared that it
/// does not care if it is moved after being pinned.
pub fn listing_8_10_unpin_enables_the_safe_pin_api() {
    let mut value = 1_u32;
    {
        let mut pinned = Pin::new(&mut value);
        *pinned = 2; // DerefMut is safe because u32: Unpin
    }
    assert_eq!(value, 2);

    let boxed = Box::pin(3_u32);
    let inner = Pin::into_inner(boxed); // safe because u32: Unpin
    assert_eq!(*inner, 3);

    let mut future = ReadyAfter::new(10, 0);
    let pinned_future = Pin::new(&mut future); // safe because ReadyAfter: Unpin
    assert_eq!(pinned_future.poll(), Poll::Ready(10));
}

/// `Unpin` is an auto-trait: a type is `Unpin` only if all its members are.
/// `PhantomPinned` opts a type out, making it `!Unpin`:
///
/// ```compile_fail,E0277
/// use std::marker::PhantomPinned;
///
/// struct NotUnpin {
///     _pin: PhantomPinned,
/// }
///
/// fn assert_unpin<T: Unpin>() {}
/// assert_unpin::<NotUnpin>();
/// ```
///
/// `Box<T>` is the documented exception: it is unconditionally `Unpin`, even
/// when `T` is not, because moving a `Box<T>` moves the pointer and not the
/// `T` on the heap. Note that this still does not let you move `T` itself out
/// of a `Pin<Box<T>>`:
///
/// ```compile_fail,E0277
/// use std::marker::PhantomPinned;
/// use std::pin::Pin;
///
/// struct NotUnpin {
///     _pin: PhantomPinned,
/// }
///
/// let pinned = Box::pin(NotUnpin { _pin: PhantomPinned });
/// let _unpinned: Box<NotUnpin> = Pin::into_inner(pinned);
/// ```
pub fn unpin_is_auto_and_box_is_always_unpin() {
    fn assert_unpin<T: Unpin>() {}

    assert_unpin::<u32>();
    assert_unpin::<(u8, u64)>();
    // The exception: Box<NotUnpin> is Unpin even though NotUnpin is not.
    assert_unpin::<Box<NotUnpin>>();

    let pinned = Box::pin(NotUnpin::new(7));
    let target = &*pinned as *const NotUnpin;
    let moved = pinned; // moves the Box pointer, not the NotUnpin on the heap
    assert_eq!(&*moved as *const NotUnpin, target);
    assert_eq!(moved.value, 7);
}

/// Listing 8-11: stack pinning with `pin_mut!`.
///
/// The macro first moves the caller's variable into its own binding, then
/// shadows it with `Pin<&mut _>`. The shadowing prevents using the unpinned
/// value while the pin exists; the move prevents using it *after* the pinning
/// scope ends. Without the move, this code would compile and could poll a
/// `!Unpin` value and then use its `&mut` unpinned:
///
/// ```compile_fail,E0382
/// use std::pin::Pin;
/// use rust_for_rustaceans::pin_mut;
///
/// let future = String::from("a !Unpin-like owner");
/// {
///     pin_mut!(future);
///     let _ = &future;
/// }
/// let _unpinned_again = future; // use of moved value
/// ```
///
/// `Pin::set` safely replaces a pinned value in place (it drops the old value
/// without returning it, so no unpinned access to the old value is possible).
///
/// The standard library now ships `std::pin::pin!`, which the book mentions as
/// a possible future addition; it is demonstrated here as the safe successor
/// to the macro.
pub fn listing_8_11_pin_mut_pins_to_the_stack() {
    let future = NotUnpin::new(5);
    {
        pin_mut!(future);
        assert_eq!(future.value, 5);
        // Safe replacement in place: the old value is dropped, not moved out.
        future.set(NotUnpin::new(6));
        assert_eq!(future.value, 6);
    }

    // Modern stable Rust: `std::pin::pin!` does the same stack pinning safely.
    let value = NotUnpin::new(7);
    let mut pinned = std::pin::pin!(value);
    assert_eq!(pinned.value, 7);
    pinned.set(NotUnpin::new(8));
    assert_eq!(pinned.value, 8);
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn listing_8_8_future_poll_takes_pin_of_self_runs() {
        listing_8_8_future_poll_takes_pin_of_self();
    }

    #[test]
    fn listing_8_9_pin_wraps_a_pointer_and_derefs_to_the_target_runs() {
        listing_8_9_pin_wraps_a_pointer_and_derefs_to_the_target();
    }

    #[test]
    fn listing_8_10_unpin_enables_the_safe_pin_api_runs() {
        listing_8_10_unpin_enables_the_safe_pin_api();
    }

    #[test]
    fn unpin_is_auto_and_box_is_always_unpin_runs() {
        unpin_is_auto_and_box_is_always_unpin();
    }

    #[test]
    fn listing_8_11_pin_mut_pins_to_the_stack_runs() {
        listing_8_11_pin_mut_pins_to_the_stack();
    }

}
