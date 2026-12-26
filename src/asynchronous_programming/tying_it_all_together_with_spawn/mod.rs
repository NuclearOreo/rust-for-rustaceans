//! # Tying It All Together with spawn
//!
//! > When working with asynchronous executors, you may come across an operation
//! > that spawns a future. ... The solution is to make each client future its
//! > own task and leave it to the executor to multiplex among all the tasks.
//! > Which, you guessed it, you do by spawning the future.
//!
//! > When you spawn a future and thus make it a task, it’s sort of like
//! > spawning a thread. The future continues running in the background and is
//! > multiplexed concurrently with any other tasks given to the executor.
//! > However, unlike a spawned thread, spawned tasks still depend on being
//! > polled by the executor. If the executor stops running, either because you
//! > drop it or because your code no longer runs the executor’s code, those
//! > spawned tasks will stop making progress.
//!
//! > Multi-threaded executors often spawn background threads that continue to
//! > poll tasks even if the executor yields control back to the user’s code,
//! > but not all executors do this, so check your executor before you rely on
//! > that behavior!
//!
//! # Dependency-free modeling
//!
//! The socket, listener, and executor are deterministic standard-library
//! models rather than OS I/O or Tokio:
//!
//! * [`sequential_server`] is Listing 8-14: `server` awaits `handle_client`
//!   inline, so only one connection is handled at a time.
//! * [`manual_executor`] is Listing 8-15: clients are kept in a `Vec` and
//!   busy-polled by the server loop, which handles many clients concurrently
//!   but wastes polls and cannot await.
//! * [`spawn`] is Listing 8-16: each client future is spawned as its own task;
//!   the model executor multiplexes the root server future and client tasks,
//!   shows that spawned tasks stop when the executor stops polling, and checks
//!   that a client future is `Send` so a multithreaded executor could split
//!   tasks across threads.
//!
//! | Module | Book listing | What it pins down |
//! | --- | --- | --- |
//! | [`sequential_server`] | Listing 8-14 | one connection at a time; `handle_client(stream).await?` blocks the accept loop |
//! | [`manual_executor`] | Listing 8-15 | clients kept in a `Vec` and polled manually; concurrent but busy-looping and single-task |
//! | [`spawn`] | Listing 8-16 | spawned futures become separate tasks; executor multiplexes them; tasks stop when the executor stops; `Send` enables parallel executors |

pub mod manual_executor;
pub mod sequential_server;
pub mod spawn;
