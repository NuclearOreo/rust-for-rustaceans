//! # What’s the Deal with Asynchrony?
//!
//! > Computers are fast. Really fast. So fast, in fact, that they spend most
//! > of their time waiting for things to happen. ... It’s waiting for a network
//! > packet to arrive, for the mouse to move, for the disk to finish writing
//! > some bytes, or maybe even just for a read from main memory to complete.
//!
//! > Synchronous interfaces allow your program (or rather, a single thread in
//! > your program) to execute only a single operation at a time; each operation
//! > has to wait for the previous synchronous operation to finish before it
//! > gets to run.
//!
//! > An interface that performs operations sequentially in this way is also
//! > often referred to as _blocking_, since the operation in the interface
//! > that has to wait for some external event to happen in order for it to
//! > make progress _blocks_ further execution until that event happens.
//!
//! > Multithreading gives you _concurrency_—the ability to have multiple
//! > independent operations that can be executed at any one time. ...
//! > concurrency means that the execution of your tasks is interleaved, whereas
//! > parallelism means that multiple tasks are executing at the same time.
//!
//! > An asynchronous interface is one that may not yield a result straightaway,
//! > and may instead indicate that the result will be available at some later
//! > time. This gives the caller the opportunity to do something else in the
//! > meantime rather than having to go to sleep until that particular operation
//! > completes. In Rust parlance, an asynchronous interface is a method that
//! > returns a `Poll`, as defined in Listing 8-1.
//!
//! > Types that implement the `Future` trait are known as _futures_ and
//! > represent values that may not be available yet. A future could represent
//! > the next time a network packet comes in, the next time the mouse cursor
//! > moves, or just the point at which some amount of time has elapsed. You
//! > can read `Future<Output = Foo>` as “a type that will produce a `Foo` in
//! > the future.”
//!
//! > In general, you should not poll a future again after it has returned
//! > `Poll::Ready`. If you do, the future is well within its rights to panic.
//! > A future that is safe to poll after it has returned `Ready` is sometimes
//! > referred to as a fused future.
//!
//! The listings here are modeled with standard-library [`std::task::Poll`] for
//! Listing 8-1 and a local [`standardized_polling::Future`] trait for Listing
//! 8-2. The real [`std::future::Future`] trait adds `Pin` and `Context`; that
//! is the subject of *Ergonomic Futures* and *Going to Sleep*.
//!
//! | Module | Book subsection | What it pins down |
//! | --- | --- | --- |
//! | [`synchronous_interfaces`] | *Synchronous Interfaces* | blocking interfaces: one operation at a time, no return until completion |
//! | [`multithreading`] | *Multithreading* | concurrency vs parallelism, OS thread multiplexing, and `Rc`/`Cell`/`RefCell` → `Arc<Mutex<_>>` |
//! | [`asynchronous_interfaces`] | *Asynchronous Interfaces* | Listing 8-1 `Poll<T>`, nonblocking interfaces, polling two sources in a loop |
//! | [`standardized_polling`] | *Standardized Polling* | Listing 8-2 simplified `Future`, `recv`/`keypress`, and fused vs one-shot futures |

pub mod asynchronous_interfaces;
pub mod multithreading;
pub mod standardized_polling;
pub mod synchronous_interfaces;
