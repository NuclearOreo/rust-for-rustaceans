//! Chapter 8 — *Asynchronous Programming*.
//!
//! > Asynchronous programming is, as the name implies, programming that is
//! > not synchronous. At a high level, an asynchronous operation is one that
//! > executes in the background—the program won’t wait for the asynchronous
//! > operation to complete but will instead continue to the next line of code
//! > immediately. ... To really understand the asynchronous programming model
//! > and how it works in Rust, we have to first dig into what the alternative
//! > is. That is, we need to understand the _synchronous_ programming model
//! > before we can understand the _asynchronous_ one.
//!
//! > This is important in both clarifying the concepts and demonstrating the
//! > tradeoffs of using asynchronous programming: an asynchronous solution is
//! > not always the right one!
//!
//! This chapter's sections:
//!
//! | Section | Module | Status |
//! | --- | --- | --- |
//! | *What’s the Deal with Asynchrony?* | [`whats_the_deal_with_asynchrony`] | covered: synchronous vs asynchronous interfaces, `Poll`, `Future`, threads, concurrency vs parallelism |
//! | *Ergonomic Futures* | [`ergonomic_futures`] | covered: Listings 8-3 to 8-12; manual vs `async`/`await` state machines, generator sizes, `Pin`, `Unpin`, `pin_mut!` |
//! | *Going to Sleep* | [`going_to_sleep`] | covered: Listing 8-13 `Context`/`Waker`, poll contract, leaf futures, reactor, runnable tasks, subexecutors, and blocking in async code |
//! | *Tying It All Together with spawn* | [`tying_it_all_together_with_spawn`] | covered: Listings 8-14 to 8-16; sequential vs manual-executor vs spawned client tasks, stopping an executor, and `Send` task futures |
//!
//! # Dependency-free modeling
//!
//! These sections need nothing beyond the standard library. The first section
//! uses [`std::task::Poll`] directly for Listing 8-1 and models Listing 8-2's
//! simplified `Future` trait locally. *Ergonomic Futures* uses the real
//! [`std::future::Future`] trait for its `async`/`await` demos (polled with a
//! no-op waker), plus a local `Pin`-based trait for Listing 8-8. *Going to
//! Sleep* introduces `Context` and `Waker`, using `std::task::Wake` plus
//! deterministic executor/reactor/queue models. *Tying It All Together with
//! spawn* adds a deterministic server/listener model and a model executor that
//! multiplexes a root task with spawned client tasks.

pub mod ergonomic_futures;
pub mod going_to_sleep;
pub mod tying_it_all_together_with_spawn;
pub mod whats_the_deal_with_asynchrony;
