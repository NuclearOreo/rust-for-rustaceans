# Rust for Rustaceans — Study Sandbox

A hands-on workspace for working through **[*Rust for Rustaceans*](https://rust-for-rustaceans.com) by Jon Gjengset**.

The book is a sequel to *The Rust Programming Language*: it assumes you can already write Rust and focuses on the parts that separate working code from well-designed code — memory models, the trait system, API design, error handling, macros, async, unsafe, FFI, `no_std`, and the wider ecosystem.

This repo is not a reimplementation of the book. It's a scratchpad where each chapter gets a module, and each concept gets a small, tested code sample. Keep the book open, type the examples yourself, break them, fix them.

## Repository Layout

```text
.
├── Cargo.toml              # library crate, edition 2024, no dependencies; Ch. 5 features/metadata, Ch. 6 harness = false test
├── build.rs                # Ch. 5: declares cargo::rustc-check-cfg=cfg(ci)
├── src/
│   ├── lib.rs              # module tree root
│   ├── foundation/         # Ch. 1 — Foundations
│       ├── mod.rs
│       ├── memory/         # "Talking About Memory"
│       │   ├── mod.rs
│       │   ├── terminology.rs   # values, places, variables, pointers
│       │   ├── variables.rs     # high-level (flows) vs low-level (slots) models
│       │   └── regions.rs       # stack, heap, static memory
│       ├── ownership/      # "Ownership"
│       │   ├── mod.rs
│       │   ├── move_and_copy.rs # Listing 1-3, Copy vs move
│       │   └── dropping.rs      # recursive drop, drop order
│       └── borrowing/      # "Borrowing and Lifetimes"
│           ├── mod.rs
│           ├── shared.rs        # &T: shared, Copy, immutable
│           ├── mutable.rs       # &mut T: exclusive, must leave a value
│           ├── interior_mutability.rs   # mutating through a &
│           ├── lifetimes.rs     # the borrow checker; lifetimes as regions
│           ├── generic_lifetimes.rs     # references inside your own types
│           └── variance.rs      # covariant / invariant / contravariant
│   ├── types/              # Ch. 2 — Types
│       ├── mod.rs
│       ├── types_in_memory/     # "Types in Memory"
│       │   ├── mod.rs
│       │   ├── alignment.rs     # natural alignment, byte boundaries, misaligned reads
│       │   ├── layout.rs        # Listing 2-1; repr(C)/repr(Rust)/packed/align/transparent
│       │   ├── complex_types.rs # tuple, array, union, enum + discriminant
│       │   └── dynamically_sized_types.rs  # Sized, ?Sized, wide pointers
│       ├── traits_and_trait_bounds/  # "Traits and Trait Bounds"
│       │   ├── mod.rs
│       │   ├── compilation_and_dispatch.rs  # Listings 2-2/2-3; monomorphization, vtables
│       │   ├── generic_traits.rs           # trait Foo<T> vs trait Foo { type Bar; }
│       │   ├── coherence_and_the_orphan_rule.rs  # Listings 2-4/2-5
│       │   ├── trait_bounds.rs             # where clauses, derive, HRTBs, Listing 2-6
│       │   └── marker_traits.rs            # Send/Sync, auto traits, typestates
│       └── existential_types/   # "Existential Types"
│           ├── mod.rs
│           ├── inference_and_naming.rs       # where inference stops; unnameable closures
│           ├── return_position_impl_trait.rs # opaque returns, async fn, zero-cost erasure
│           ├── argument_position_impl_trait.rs  # sugar for an unnamed generic parameter
│           └── associated_type_position.rs   # `type IntoIter = impl Iterator<..>`: nightly only
│   ├── designing_interfaces/  # Ch. 3 — Designing Interfaces
│       ├── mod.rs
│       ├── unsurprising/      # "Unsurprising"
│       │   ├── mod.rs
│       │   ├── naming.rs      # iter / into_inner / …Error conventions
│       │   ├── common_traits.rs  # Debug, Send/Sync/Unpin, Clone/Default, comparison; not Copy
│       │   ├── ergonomic_trait_implementations.rs  # &T, &mut T, Box<T>, IntoIterator for references
│       │   ├── wrapper_types.rs  # Deref, AsRef, From/Into, Borrow
│       │   └── deref_and_inherent_methods.rs  # static fn instead of an inherent method
│       ├── flexible/          # "Flexible"
│       │   ├── mod.rs
│       │   ├── contracts.rs   # Listing 3-1; requirements vs promises, Cow, impl AsRef
│       │   ├── generic_arguments.rs  # relaxing an argument, E0283, who picks dynamic dispatch
│       │   ├── object_safety.rs      # dyn Notifier, where Self: Sized, dyn Seek, drop glue
│       │   ├── borrowed_vs_owned.rs  # Cow, caller-controlled allocation, Copy ≠ cheap, lifetimes
│       │   └── fallible_destructors.rs  # explicit destructor + best-effort Drop, Option/mem::take
│       ├── obvious/           # "Obvious"
│       │   ├── mod.rs
│       │   ├── documentation.rs  # # Errors/# Panics as clippy-enforced docs, end-to-end example, doc(alias/hidden/cfg)
│       │   ├── semantic_typing.rs  # bools → enums, unit newtypes, capability token, bool+pointer → enum
│       │   ├── typestates.rs       # Listing 3-2; PhantomData stages vs an enum that panics
│       │   └── must_use.rs         # #[must_use] on fn/type/trait: a warning, not a rule
│       └── constrained/       # "Constrained"
│           ├── mod.rs
│           ├── type_modifications.rs  # Listings 3-3/3-4; private field breaks ctor + patterns, non_exhaustive, pub(crate)
│           ├── trait_implementations.rs  # Listings 3-5/3-6; E0034 ambiguity, blanket impls, sealed traits
│           ├── reexports.rs   # Listing 3-7; dependency major versions are distinct types, newtype/impl Trait, semver trick
│           ├── auto_traits.rs # Listing 3-8; is_normal::<T>(), Send/Sync/Unpin/UnwindSafe through impl Trait
│           └── hidden_items.rs  # #[doc(hidden)]: nameable but not contract; its auto-traits still are
│   ├── error_handling/     # Ch. 4 — Error Handling
│       ├── mod.rs
│       ├── representing_errors/  # "Representing Errors"
│       │   ├── mod.rs
│       │   ├── enumeration.rs          # Listing 4-1; CopyError::In/Out, Error/Display/Debug/Send/Sync/'static, map_err not From
│       │   ├── opaque_errors.rs        # concrete DecodeError (line/status, private cause), BoxError, downcasting, TypeId, size
│       │   └── special_error_cases.rs  # Result<T,()> vs Option, unit struct error, never type, thread::Result
│       └── propagating_errors/   # "Propagating Errors"
│           ├── mod.rs
│           ├── question_mark.rs        # ? is unwrap-or-return; one From hop per ?; E0277 both directions
│           ├── from_and_into.rs        # implement From / use Into in bounds; 1.41 two-way conversion; ? uses From not Into
│           └── try_blocks.rs           # Listing 4-2 skips cleanup; try { } is E0658; closure and labelled-block stand-ins
│   ├── project_structure/  # Ch. 5 — Project Structure
│       ├── mod.rs
│       ├── features/     # "Features"
│       │   ├── mod.rs
│       │   ├── defining_and_including.rs  # Listings 5-1–5-3; optional deps as features; union-of-dependents model
│       │   └── using_features.rs           # #[cfg] placements, cfg!, non_exhaustive field, cfg-gated API
│       ├── workspaces/   # "Workspaces"
│       │   ├── mod.rs
│       │   ├── layout.rs  # Listings 5-4/5-5; shared Cargo.lock/target; -p/--workspace; recompilation graph model
│       │   └── intra_workspace_dependencies.rs  # path vs version; same-name foo::Type is E0308; CI both configs
│       ├── project_configuration/  # "Project Configuration"
│       │   ├── mod.rs
│       │   ├── crate_metadata.rs  # description/readme/publish/keywords/categories/exclude; CARGO_PKG_* metadata demo
│       │   ├── patches.rs  # Listings 5-6/5-7; patch major-version matching model; patches stay local to manifest
│       │   └── profiles.rs  # Listing 5-8; opt-level/codegen-units/lto/debug/panic; dev vs release profile demos
│       ├── conditional_compilation/  # "Conditional Compilation"
│       │   ├── mod.rs
│       │   ├── options.rs  # feature/os/context/tool/arch/compiler cfgs; combinators; cfg_attr; cfg(test) both sides
│       │   ├── dependencies.rs  # Listing 5-9; which cfg categories work in [target.'cfg(..)'.dependencies]
│       │   └── custom_options.rs  # --cfg=ci via RUSTFLAGS; check-cfg in build.rs; local vs ci branch
│       └── versioning/   # "Versioning"
│           ├── mod.rs
│           ├── semver.rs  # major/minor/patch bump rules; Version ordering with -alpha.N
│           ├── minimum_versions.rs  # MSRV range `2, <2.7`; hugs 1.7.3 vs <1.6 conflict; -Zminimal-versions model
│           └── unreleased_versions.rs  # after-release alpha workflow 2.0.3 -> 2.0.4-alpha.1 -> 2.1.0-alpha.1
│   ├── testing/          # Ch. 6 — Testing
│       ├── mod.rs
│       ├── rust_testing_mechanisms/  # "Rust Testing Mechanisms"
│       │   ├── mod.rs
│       │   ├── test_harness.rs  # #[test] descriptors, should_panic/ignore, harness flags; Listing 6-1 in Cargo.toml + tests/
│       │   ├── cfg_test.rs      # mocking via generics, Listings 6-2/6-3 test-only accessor, Listing 6-4 bookkeeping
│       │   └── doctests.rs      # Listing 6-5 hidden # lines, auto main, ?, attributes, Listing 6-6 compile_fail
│       └── additional_testing_tools/  # "Additional Testing Tools"
│           ├── mod.rs
│           ├── linting.rs       # clippy correctness lints, allow(...), recommended compiler lints
│           ├── test_generation.rs  # Arbitrary model, Listing 6-7 fuzz target, oracle property test, operation shrinking
│           ├── test_augmentation.rs  # Listing 6-8 no_run, Miri's detects, Loom-style schedule enumeration
│           └── performance_testing.rs  # Listings 6-9 to 6-11: black_box, percentiles, measured region excludes I/O
│   ├── macros/           # Ch. 7 — Macros
│       ├── mod.rs
│       ├── declarative_macros/  # "Declarative Macros"
│       │   ├── mod.rs
│       │   ├── when_to_use_them.rs  # Listings 7-1 to 7-3; test_battery!, clone_from_copy!, generics vs macros
│       │   ├── how_they_work.rs      # token trees, deferred parsing, valid output positions
│       │   ├── matchers_and_transcribers.rs  # Listing 7-4; fragment types, $() repetition
│       │   └── hygiene.rs  # Listings 7-5/7-6; shared namespaces, qualified paths/$crate, textual scoping, #[macro_export]
│       └── procedural_macros/  # "Procedural Macros"
│           ├── mod.rs
│           ├── token_model.rs  # dependency-free model of TokenStream/TokenTree/Span
│           ├── types_of_procedural_macros.rs  # function-like, attribute, derive flavors
│           ├── the_cost_of_procedural_macros.rs  # compile-time cost model
│           ├── so_you_think_you_want_a_macro.rs  # when to use each flavor; four attribute use cases
│           └── how_do_they_work.rs  # Listing 7-7, TokenStream/Display/extend, spans, compile_error!, hygiene
│   └── asynchronous_programming/  # Ch. 8 — Asynchronous Programming
│       ├── mod.rs
│       ├── whats_the_deal_with_asynchrony/  # "What's the Deal with Asynchrony?"
│       │   ├── mod.rs
│       │   ├── synchronous_interfaces.rs   # blocking interfaces; one operation at a time
│       │   ├── multithreading.rs           # concurrency vs parallelism; Rc/Cell/RefCell → Arc<Mutex>
│       │   ├── asynchronous_interfaces.rs  # Listing 8-1 Poll<T>; polling two sources in a loop
│       │   └── standardized_polling.rs     # Listing 8-2 simplified Future; fused futures
│       ├── ergonomic_futures/  # "Ergonomic Futures"
│       │   ├── mod.rs
│       │   ├── manual_and_async.rs  # Listings 8-3 to 8-5; async forward vs manual Forward<T> state machine
│       │   ├── generators.rs        # Listing 8-6; yield is unstable, persisted locals, generator size
│       │   ├── pin_and_unpin.rs     # Listings 8-8 to 8-11; Pin/Unpin, Box exception, pin_mut!, std::pin::pin!
│       │   └── back_to_the_future.rs  # Listings 8-7/8-12; self-referential !Unpin futures and hidden .await pinning
│       ├── going_to_sleep/  # "Going to Sleep"
│       │   ├── mod.rs
│       │   ├── waking_up.rs            # Listing 8-13 Context/Waker; executor-defined wake/clone/drop
│       │   ├── poll_contract.rs        # leaf channel future, reactor model, passthrough inheritance
│       │   ├── waking_is_a_misnomer.rs # wake marks one task runnable; bouncing tasks keep executor awake
│       │   ├── tasks_and_subexecutors.rs  # per-task wakers; select wraps wakers and polls only woken child
│       │   └── blocking_in_async_code.rs  # blocking poll starves peers; thread offload + channel wake
│       └── tying_it_all_together_with_spawn/  # "Tying It All Together with spawn"
│           ├── mod.rs
│           ├── sequential_server.rs  # Listing 8-14; handle_client.await handles one client at a time
│           ├── manual_executor.rs    # Listing 8-15; clients in a Vec, busy-polled by the server loop
│           └── spawn.rs              # Listing 8-16; spawned tasks multiplexed, stopped, and Send-checked
├── tests/
│   ├── integration_harness.rs  # integration test: separate crate, sees the library compiled without cfg(test)
│   └── harnessless.rs          # Listing 6-1: [[test]] harness = false, own fn main
├── book/
│   ├── Rust_for_Rustaceans.md    # local copy of the book text (for reference/grepping)
│   └── Rust_for_Rustaceans.pdf
└── target/                 # build artifacts (gitignored)
```

**Directories are named for the chapter, not its number.** `foundation/`, not `chapter_1/`; `types/`, not `chapter_2/`. The chapter number lives in the progress table below, where it is actually useful for ordering, and nowhere in the module path — so `use` statements and test filters read as the topic they are about. Chapter titles that are Rust keywords are adjusted: *Unsafe Code* becomes `unsafe_code/`, since `unsafe` cannot be an identifier.

Sections of the book become subdirectories, one file per subsection, with the module docs quoting the book and every claim backed by a test. A demo function is a small function plus a `#[cfg(test)]` module that calls it. Illegal programs (the ones the compiler rejects) are written as `compile_fail` doctests, so `cargo test` verifies that `rustc` still rejects them with the expected error code — `E0382` for use after move, `E0184` for `Copy` plus `Drop`, and so on.

## Prerequisites

Install a Rust toolchain via [rustup](https://rustup.rs):

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

The crate uses **edition 2024**, so it needs a reasonably recent stable toolchain (verified against `rustc 1.99.1`). Check with:

```sh
rustc --version
```

## Commands

```sh
cargo check            # fast type-check of the whole crate
cargo test             # run every exercise's unit tests
cargo test listing_1_3            # run a single test by name (substring match)
cargo test ownership::            # run everything under one section
cargo test foundation::           # run everything under one chapter
cargo test --no-default-features  # Ch. 5 feature matrix: study features off
cargo test --all-features         # Ch. 5 feature matrix: every study feature on
cargo test --release              # Ch. 5 profiles: debug assertions and overflow checks off
RUSTFLAGS='--cfg=ci' cargo test    # Ch. 5 custom cfg: ci branch instead of local
cargo test --test harnessless     # Ch. 6 Listing 6-1: the harness = false test runner
cargo run              # no-op: this is a library crate, there is no main()
cargo clippy --all-targets        # lints (if clippy is installed)
cargo doc --open       # browse generated docs for the crate
```

## Adding a Chapter

Name the directory for the chapter title in `snake_case` — `types`, not `chapter_2` — and name each file inside it for the section it covers.

1. Create the module directory and file:

   ```sh
   mkdir -p src/types
   cp src/foundation/ownership/move_and_copy.rs src/types/layout.rs
   ```

2. Wire it up:

   ```rust
   // src/types/mod.rs
   pub mod layout;
   ```

   ```rust
   // src/lib.rs
   pub mod foundation;
   pub mod types;
   ```

3. Rename the copied function and its test away from the ones you copied, then run `cargo test`.

Conventions used here:

- One directory per chapter, named after the chapter title; one file per section of that chapter.
- One `#[cfg(test)] mod test` per file — tests live beside the code they exercise.
- Chapter and section modules are `pub`, and so are the demo functions. This is deliberate, not exposure for its own sake: `rustdoc` only collects `compile_fail` doctests from public items, so the rejected programs are verified only if the path to them is public.
- `#[allow(dead_code)]` is fine while experimenting; remove it once the file's contents are used.
- Prefer `cargo test` over `cargo run`: every claim in the book should be something you can assert on.

## Chapter Progress

| # | Chapter | Directory | Status |
| --- | --- | --- | --- |
| 1 | Foundations | `src/foundation/` | ✅ *Talking About Memory* · *Ownership* · *Borrowing and Lifetimes* |
| 2 | Types | `src/types/` | ✅ *Types in Memory* · *Traits and Trait Bounds* · *Existential Types* |
| 3 | Designing Interfaces | `src/designing_interfaces/` | ✅ *Unsurprising* · *Flexible* · *Obvious* · *Constrained* |
| 4 | Error Handling | `src/error_handling/` | ✅ *Representing Errors* · *Propagating Errors* |
| 5 | Project Structure | `src/project_structure/` | ✅ *Features* · *Workspaces* · *Project Configuration* · *Conditional Compilation* · *Versioning* |
| 6 | Testing | `src/testing/` | ✅ *Rust Testing Mechanisms* · *Additional Testing Tools* |
| 7 | Macros | `src/macros/` | ✅ *Declarative Macros* · *Procedural Macros* |
| 8 | Asynchronous Programming | `src/asynchronous_programming/` | ✅ *What’s the Deal with Asynchrony?* · *Ergonomic Futures* · *Going to Sleep* · *Tying It All Together with spawn* |
| 9 | Unsafe Code | `src/unsafe_code/` | not started |
| 10 | Concurrency (and Parallelism) | `src/concurrency/` | not started |
| 11 | Foreign Function Interfaces | `src/foreign_function_interfaces/` | not started |
| 12 | Rust Without the Standard Library | `src/rust_without_the_standard_library/` | not started |
| 13 | The Rust Ecosystem | `src/rust_ecosystem/` | not started |

Directories are listed as they will be named when created; `foundation/`, `types/`, `designing_interfaces/`, `error_handling/`, `project_structure/`, `testing/`, `macros/`, and `asynchronous_programming/` exist so far. Chapter 8 is complete. Update the status column as you go: ⏳ in progress, ✅ done, ⏭️ skipped.

## Notes

- `.pi/skills/rust-for-rustaceans-nav/SKILL.md` is a Pi agent skill that re-orients a fresh session in this repo: layout, conventions, verification loop, and the traps that have already caused silent failures. Load it with `/skill:rust-for-rustaceans-nav` (or restart Pi so its description is advertised).

- `book/` is committed so the reference text is available offline and greppable, e.g. `grep -n "Lifetime Variance" book/Rust_for_Rustaceans.md`. It's the author's copyrighted work — for personal study only, no redistribution.
- Chapters are largely independent. *Foundations* and *Types* underpin everything else, so resist skipping them even if they feel familiar.
- *Asynchronous Programming*, *Unsafe Code*, and *Rust Without the Standard Library* will eventually want extra dependencies (`tokio`, `miri`, `cross`). Add them to `Cargo.toml` when you get there rather than now. Chapter 8 is complete without dependencies: it uses `std::task::{Poll, Context, Waker, Wake}`, scoped threads, channels, `Arc<Mutex<_>>`, deterministic executor/reactor/server models, and the real `std::future::Future` trait. Next is Chapter 9, *Unsafe Code*.
