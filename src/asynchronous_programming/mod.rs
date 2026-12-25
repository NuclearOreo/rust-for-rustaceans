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
//! | *Ergonomic Futures* | — | not started |
//! | *Going to Sleep* | — | not started |
//! | *Tying It All Together with spawn* | — | not started |
//!
//! # Dependency-free modeling
//!
//! This first section needs nothing beyond the standard library: it uses
//! [`std::task::Poll`] directly for Listing 8-1 and models Listing 8-2's
//! simplified `Future` trait locally. The rest of the chapter will revisit the
//! real [`std::future::Future`] trait (with `Pin` and `Context`) in *Ergonomic
//! Futures*.

pub mod whats_the_deal_with_asynchrony;
