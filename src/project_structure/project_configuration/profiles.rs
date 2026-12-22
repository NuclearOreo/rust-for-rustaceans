//! # Project Configuration — `[profile]` and Profile Overrides
//!
//! > The `[profile]` section lets you pass additional options to the Rust
//! > compiler in order to change the way it compiles your crate. These options
//! > fall primarily into three categories: performance options, debugging options,
//! > and options that change code behavior in user-defined ways. They all have
//! > different defaults depending on whether you are compiling in debug mode or
//! > in release mode (other modes also exist).
//!
//! > The three primary performance options are `opt-level` , `codegen-units` ,
//! > and `lto` . The `opt-level` option tweaks runtime performance by telling the
//! > compiler how aggressively to optimize your program ( `0` is “not at all,”
//! > `3` is “as much as you can”). The higher the setting, the more optimized your
//! > code will be, which _may_ make it run faster. Extra optimization comes at
//! > the cost of higher compile times, though ...
//!
//! > **NOTE** _You can also set_ _`opt-level` to_ _`"s"` to optimize for binary
//! > size, which may be important on embedded platforms._
//!
//! > The `codegen-units` option is about compile-time performance. It tells the
//! > compiler how many independent compilation tasks ( _code generation units_ )
//! > it is allowed to split the compilation of a single crate into. ... By
//! > default, Rust uses an effectively unbounded number of codegen units in debug
//! > mode ... and a smaller number (16 at the time of writing) in release mode.
//!
//! > The `lto` setting toggles _link-time optimization (LTO)_ , which enables the
//! > compiler (or the linker, if you want to get technical about it) to jointly
//! > optimize bits of your program, known as _compilation units_ , that were
//! > originally compiled separately. ... Rust also offers a technique known as
//! > _thin LTO_ , which allows the LTO pass to be mostly parallelized, at the cost
//! > of missing some optimizations a “full” LTO pass would have found.
//!
//! > The `[profile]` section also supports flags that aid in debugging, such as
//! > `debug` , `debug-assertions` , and `overflow-checks` . The `debug` flag tells
//! > the compiler to include debug symbols in the compiled binary. ... The
//! > `debug-assertions` flag enables the `debug_assert!` macro and other related
//! > debug code that isn’t compiled otherwise (through `cfg(debug_assertions)` ).
//! > ... The `overflow-checks` flag, as the name implies, enables overflow checks
//! > on integer operations. ... By default, these are all enabled in debug mode
//! > and disabled in release mode.
//!
//! # `[profile.*.panic]`
//!
//! > The `[profile]` section has another flag that deserves its own subsection:
//! > `panic` . This option dictates what happens when code in your program calls
//! > `panic!` , either directly or indirectly through something like `unwrap` .
//! > You can set `panic` to either `unwind` (the default on most platforms) or
//! > `abort` .
//!
//! > Normally in Rust, when your program panics, the thread that panicked starts
//! > _unwinding_ its stack. ... A thread that unwinds will drop all values on the
//! > stack normally, which gives the values a chance to clean up resources,
//! > report errors, and so on.
//!
//! > When a thread panics and unwinds, other threads continue running
//! > unaffected. ... That is, the panic is generally isolated to the thread in
//! > which the panic occurred.
//!
//! > The bookkeeping needed to support unwinding is not free ... Rust therefore
//! > supports a different panic mode: `abort` ensures the whole program simply
//! > exits immediately when a panic occurs. In this mode, no threads get to do
//! > any cleanup.
//!
//! > **WARNING** _The panic setting is global—if you set it to_ _`abort` , all
//! > your dependencies are also compiled with_ _`abort` ._
//!
//! > You may have noticed that when a thread panics, it tends to print a
//! > _backtrace_ ... You can have backtraces even with `panic=abort` by passing
//! > `-Cforce-unwind-tables` to `rustc`, which makes `rustc` include the
//! > information necessary to walk back up the stack while still terminating the
//! > program on a panic.
//!
//! # Profile overrides
//!
//! > You can set profile options for just a particular dependency, or a
//! > particular profile, using _profile overrides_ . For example, Listing 5-8
//! > shows how to enable aggressive optimizations for the `serde` crate and
//! > moderate optimizations for all other crates in debug mode, using the
//! > `[profile.<profile-name>.package.<crate-name>]` syntax.
//!
//! Listing 5-8: overriding profile options for a specific dependency or mode
//!
//! ```toml
//! [profile.dev.package.serde]
//! opt-level = 3
//! [profile.dev.package."*"]
//! opt-level = 2
//! ```
//!
//! > This kind of optimization override can be handy if some dependency would be
//! > prohibitively slow in debug mode (such as decompression or video encoding),
//! > and you need it optimized so that your test suite won’t take several days to
//! > complete. You can also specify global profile defaults using a
//! > `[profile.dev]` (or similar) section in the Cargo configuration file in
//! > _~/.cargo/config_ .
//!
//! > When you set optimization parameters for a specific dependency, keep in mind
//! > that the parameters apply only to the code compiled as part of that crate;
//! > if `serde` in this example has a generic method or type that you use in your
//! > crate, the code of that method or type will be monomorphized and optimized
//! > in _your_ crate, and _your_ crate’s profile settings will apply, not those
//! > in the profile override for `serde` .
//!
//! The crate uses the default dev/test and release profiles, so the
//! debugging-flag demos below pass under `cargo test` and again under
//! `cargo test --release` with the opposite branch. The panic-mode and
//! override configuration stay manifest text because switching them would
//! change the whole build of this crate, not just one module.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicUsize, Ordering};

// ---------------------------------------------------------------------------
// Demos
// ---------------------------------------------------------------------------

/// > The `debug-assertions` flag enables the `debug_assert!` macro and other
/// > related debug code that isn’t compiled otherwise (through
/// > `cfg(debug_assertions)` ).
///
/// The dev/test profile enables debug assertions; the release profile disables
/// them. A failing `debug_assert!` panics exactly when `cfg(debug_assertions)`
/// is on.
pub fn debug_assertions_are_a_profile_flag() {
    let debug_assertions = cfg!(debug_assertions);

    let panicked = catch_unwind(AssertUnwindSafe(|| {
        debug_assert!(false, "debug assertions are compiled in");
    }))
    .is_err();

    assert_eq!(panicked, debug_assertions);
}

/// > The `overflow-checks` flag, as the name implies, enables overflow checks on
/// > integer operations. This slows them down ... but can help you catch tricky
/// > bugs early on. By default, these are all enabled in debug mode and disabled
/// > in release mode.
///
/// Under the default profiles, `u8::MAX + 1` panics in dev/test and wraps in
/// release. `black_box` keeps the arithmetic out of the optimizer's constant
/// folder so the check is a runtime decision.
pub fn overflow_checks_are_a_profile_flag() {
    let max = std::hint::black_box(u8::MAX);
    let one = std::hint::black_box(1_u8);

    let panicked = catch_unwind(|| std::hint::black_box(max + one)).is_err();
    assert_eq!(panicked, cfg!(debug_assertions));
}

/// > A thread that unwinds will drop all values on the stack normally, which
/// > gives the values a chance to clean up resources, report errors, and so on.
///
/// The default `panic = "unwind"` profile runs destructors while unwinding and
/// lets `catch_unwind` catch the panic at the boundary (only the panicking
/// thread's stack unwinds).
pub fn unwinding_runs_destructors_and_can_be_caught() {
    struct DropGuard<'a>(&'a AtomicUsize);

    impl Drop for DropGuard<'_> {
        fn drop(&mut self) {
            self.0.fetch_add(1, Ordering::SeqCst);
        }
    }

    let drops = AtomicUsize::new(0);
    let result = catch_unwind(AssertUnwindSafe(|| {
        let _guard = DropGuard(&drops);
        panic!("unwind this thread's stack");
    }));

    assert!(result.is_err(), "catch_unwind catches an unwinding panic");
    assert_eq!(
        drops.load(Ordering::SeqCst),
        1,
        "the stack value was dropped while unwinding"
    );
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn debug_assertions_are_a_profile_flag_runs() {
        debug_assertions_are_a_profile_flag();
    }

    #[test]
    fn overflow_checks_are_a_profile_flag_runs() {
        overflow_checks_are_a_profile_flag();
    }

    #[test]
    fn unwinding_runs_destructors_and_can_be_caught_runs() {
        unwinding_runs_destructors_and_can_be_caught();
    }
}
