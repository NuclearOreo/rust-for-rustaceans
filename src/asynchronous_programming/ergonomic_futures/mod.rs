//! # Ergonomic Futures
//!
//! > Writing a type that implements `Future` in the way I’ve described so far
//! > is quite a pain. ...
//!
//! > Since each call to `poll` starts at the top of the function, you’d need
//! > to package the necessary state to continue from the last place the code
//! > yielded.
//!
//! > We just hand-wrote a _state machine_: a type that has a number of possible
//! > states and moves between them in response to particular events.
//!
//! > Rust 1.39 gave us the `async` keyword and the closely related `await`
//! > postfix operator ... Together, they provide a much more convenient
//! > mechanism for writing asynchronous state machines like the one in Listing
//! > 8-5.
//!
//! > Briefly described, a generator is a chunk of code with some extra
//! > compilergenerated bits that enables it to stop, or _yield_, its execution
//! > midway through and then resume from where it last yielded later on.
//!
//! > This “return but allow me to resume later” operation is called _yielding_,
//! > which effectively means it returns while keeping some extra state on the
//! > side. ... every `await` or `yield` is really a return from the function.
//!
//! > The compiler transparently injects code to persist those variables into
//! > and read them from the generator’s associated data structure, rather than
//! > the stack, at the time of execution.
//!
//! > One subtle but important difference between the manual `forward`
//! > implementation and the `async` / `await` version is that the latter can
//! > hold references across yield points.
//!
//! > The data structure used to back a generator’s state must be able to hold
//! > the combined state at any one yield point. If your `async fn` contains,
//! > say, a `[u8; 8192]`, those 8KiB must be stored in the generator itself.
//! > Even if your `async fn` contains only smaller local variables, it must
//! > also contain any future that it awaits, since it needs to be able to poll
//! > such a future later, when `poll` is invoked.
//!
//! > With generators, these selfreferential structures are very easy to
//! > construct ... The (ingenious) solution for supporting self-referential
//! > data structures in Rust comes in the form of the `Pin` type and the
//! > `Unpin` trait. Very briefly, `Pin` is a wrapper type that prevents the
//! > wrapped type from being (safely) moved, and `Unpin` is a marker trait that
//! > says the implementing type _can_ be removed safely from a `Pin`.
//!
//! > `Pin`’s primary goal is to make sure that once you place a `T` behind a
//! > `Pin`, that `T` won’t move, as doing so might invalidate self-references
//! > stored in the `T`. If the `Pin` just held a `T` directly, then simply
//! > moving the `Pin` would be enough to invalidate that invariant!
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
//! > And that’s because the compiler hides it from you.
//!
//! The `async`/`await` demos use the real [`std::future::Future`] trait,
//! polled with a no-op waker. Listing 8-8's trait (with `Pin` but before
//! `Context`) is defined locally as [`pin_and_unpin::Future`]. The standard
//! library now also ships `std::pin::pin!`, the safe stack-pinning macro the
//! book hoped would one day arrive; it is demonstrated alongside Listing 8-11.
//!
//! | Module | Book subsection | What it pins down |
//! | --- | --- | --- |
//! | [`manual_and_async`] | *async/await* | Listings 8-3 to 8-5: async `forward` vs manual `Forward<T>` state machine |
//! | [`generators`] | *Generators* | Listing 8-6: `yield` is unstable, locals persist across yields, and generator size |
//! | [`pin_and_unpin`] | *Pin and Unpin* | Listings 8-8 to 8-11: `Pin`'s pointer design, `Unpin`'s safe API, `Box` exception, stack pinning |
//! | [`back_to_the_future`] | *Back to the Future* | Listings 8-7 and 8-12: self-referential futures are `!Unpin`, and `.await` pins the awaited future |

pub mod back_to_the_future;
pub mod generators;
pub mod manual_and_async;
pub mod pin_and_unpin;
