//! # Going to Sleep
//!
//! > If a call to `Future::poll` returns `Poll::Pending`, you need something to
//! > call `poll` again at a later time to check whether you can make progress
//! > yet. That something is usually called the _executor_. Your executor could
//! > be a simple loop that polls all the futures you are waiting on until
//! > they’ve all returned `Poll::Ready`, but that would burn a lot of CPU
//! > cycles ... Instead, we want the executor to do whatever useful work it
//! > can do, and then go to sleep. It should stay asleep until one of the
//! > futures can make progress, and only then wake up to do another pass,
//! > before going to sleep again.
//!
//! > To accommodate these many use cases, Rust introduces the notion of a
//! > `Waker`: a way to wake the executor to signal that progress can be made.
//! > The `Waker` is what makes the whole machinery around futures work. The
//! > executor constructs a `Waker` that integrates with the mechanism the
//! > executor uses to go to sleep, and passes the `Waker` in to any `Future`
//! > it polls.
//!
//! > The argument is a `Context`, not a `Waker` directly, so that we can
//! > augment the asynchronous ecosystem with additional context for futures
//! > should that be deemed necessary.
//!
//! > The primary method on `Waker` is `wake` (and the by-reference variant
//! > `wake_by_ref`), which should be called when the future can again make
//! > progress. ... whatever constructed the `Waker` gets to dictate what
//! > happens when `Waker::wake` is called, when a `Waker` is cloned, and when a
//! > `Waker` is dropped. This all happens through a manually implemented vtable
//! > ... you can see the building blocks in the `RawWakerVTable` type in the
//! > standard library.
//!
//! > The idea is fairly simple: if `Future::poll` returns `Poll::Pending`, it
//! > is the future’s responsibility to ensure that _something_ calls `wake` on
//! > the provided `Waker` when the future is next able to make progress.
//!
//! > At some point, you reach a future that does not poll other futures but
//! > instead does something like write to a network socket or attempt to
//! > receive on a channel. These are commonly referred to as _leaf futures_
//! > since they have no children.
//!
//! > A _reactor_ is the part of an executor that leaf futures register event
//! > sources with and that the executor waits on when it has no more useful
//! > work to do.
//!
//! > The reality is that `Waker::wake` is a bit of a misnomer—in reality, it
//! > signals that a particular future is _runnable_. That is, it tells the
//! > executor that it should make sure to poll this particular future when it
//! > gets around to it rather than go to sleep again, since this future can
//! > make progress.
//!
//! > The futures in an asynchronous program form a tree ... The root of each
//! > tree is the future you give to whatever the executor’s main “run” function
//! > is. These root futures are called _tasks_, and they are the only point of
//! > contact between the executor and the futures tree.
//!
//! > A future that has to make such a choice is basically a subexecutor. ... these
//! > subexecutors often wrap the `Waker` they receive in `poll`’s `Context`
//! > with their own `Waker` type before they invoke `poll` on any inner future.
//! > In the wrapping code, they mark the future they just polled as runnable in
//! > their own state before they call `wake` on the original `Waker`.
//!
//! > A good rule of thumb is that no future should be able to run for more than
//! > 1 ms without returning `Poll::Pending`.
//!
//! # Dependency-free modeling
//!
//! Everything here uses the standard library only. Rather than calling an OS
//! event loop, the executor, reactor, and runnable queues are deterministic
//! models. `std::task::Wake` is the safe API over the same four hooks the book
//! describes in `RawWakerVTable` (wake, wake by reference, clone, and drop);
//! `Waker::from(Arc<...>)` constructs the waker safely, with the `Arc` serving
//! as the per-waker data pointer.
//!
//! | Module | Book subsection | What it pins down |
//! | --- | --- | --- |
//! | [`waking_up`] | *Waking Up* | Listing 8-13 `Future::poll` with `Context`, executor-defined `Waker` wake/clone/drop behavior |
//! | [`poll_contract`] | *Fulfilling the Poll Contract* | leaf futures, internal channel wake-ups, external reactor wake-ups, nested future inheritance |
//! | [`waking_is_a_misnomer`] | *Waking Is a Misnomer* | `wake` marks one task runnable; only that task is polled; bouncing tasks keep the executor awake |
//! | [`tasks_and_subexecutors`] | *Tasks and Subexecutors* | per-task wakers, and a select subexecutor that polls only the woken child |
//! | [`blocking_in_async_code`] | *Blocking in Async Code* | a blocking poll starves peers; offloading to a thread and waking through a channel |

pub mod blocking_in_async_code;
pub mod poll_contract;
pub mod tasks_and_subexecutors;
pub mod waking_is_a_misnomer;
pub mod waking_up;
