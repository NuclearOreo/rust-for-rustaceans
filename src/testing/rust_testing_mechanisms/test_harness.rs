//! # The Test Harness
//!
//! > The compiler generates the test harness `main` function through a mix of
//! > procedural macros, which we’ll discuss in greater depth in Chapter 7, and
//! > a light sprinkling of magic. Essentially, the harness transforms every
//! > function annotated by `#[test]` into a test _descriptor_—this is the
//! > procedural macro part. It then exposes the path of each of the descriptors
//! > to the generated `main` function—this is the magic part. The descriptor
//! > includes information like the test’s name, any additional options it has
//! > set (like `#[should_panic]`), and so on. At its core, the test harness
//! > iterates over the tests in the crate, runs them, captures their results,
//! > and prints the results. So, it also includes logic to parse command line
//! > arguments (for things like `--test-threads=1`), capture test output, run
//! > the listed tests in parallel, and collect test results.
//!
//! > Integration tests (the tests in _tests/_ ) follow the same process as unit
//! > tests, with the one exception that they are each compiled as their own
//! > separate crate, meaning they can access only the main crate’s public
//! > interface and are run against the main crate compiled without
//! > `#[cfg(test)]`. A test harness is generated for each file in _tests/_ .
//! > Test harnesses are not generated for files in subdirectories under
//! > _tests/_ to allow you to have shared submodules for your tests.
//!
//! > Rust does not require that you use the default test harness. You can
//! > instead opt out of it and implement your own `main` method that represents
//! > the test runner by setting `harness = false` for a given integration test
//! > in _Cargo.toml_ , as shown in Listing 6-1.
//!
//! Listing 6-1: opting out of the standard test harness
//!
//! ```toml
//! [[test]]
//! name = "custom"
//! path = "tests/custom.rs"
//! harness = false
//! ```
//!
//! `Cargo.toml` carries that shape for `tests/harnessless.rs` (named
//! `harnessless`), and its `main` is the test runner. The harnessed integration
//! test lives in `tests/integration_harness.rs`. Neither file is compiled with
//! `cfg(test)` for the library; that flag belongs to the test crate itself.
//!
//! > The default test harness supports a number of command line arguments to
//! > configure how the tests are run. These aren’t passed to `cargo test`
//! > directly but rather to the test binary that Cargo compiles and runs for
//! > you when you run `cargo test`. To access that set of flags, pass `--` to
//! > `cargo test`, followed by the arguments to the test binary. ...
//! > The `--nocapture` flag disables the output capturing ... You can use the
//! > `--test-threads` option to limit how many tests run concurrently ... There’s
//! > also a `--skip` option for skipping tests that match a certain pattern,
//! > `--ignored` to run tests that would normally be ignored ... and `--list`
//! > to just list all the available tests. ... Keep in mind that these
//! > arguments are all implemented by the default test harness, so if you
//! > disable it (with `harness = false`), you’ll have to implement the ones you
//! > need yourself in your `main` function!

/// Whether this crate was compiled as a test binary (`rustc --test`).
///
/// Unit tests see `true`, because `cargo test --lib` builds the crate with
/// `--test`. The library linked into an integration test — and into every
/// doctest — is compiled without `--test`, so it sees `false`.
///
/// > Keep in mind that `test` is set only for the crate that is being
/// > compiled as a test. For unit tests, this is the crate being tested, as
/// > you would expect. For integration tests, however, it is the integration
/// > test binary being compiled as a test—the crate you are testing is just
/// > compiled as a library and so will not have `test` set.
pub fn library_compiled_with_cfg_test() -> bool {
    cfg!(test)
}

/// The unit-test build has `cfg(test)` set, so the same function that an
/// integration test sees return `false` returns `true` here.
pub fn unit_test_build_sets_cfg_test() {
    assert!(library_compiled_with_cfg_test());
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn unit_test_build_sets_cfg_test_runs() {
        unit_test_build_sets_cfg_test();
    }

    // A `#[test]` becomes a descriptor carrying its options. `should_panic` is
    // one of them, and the expected message is checked by the harness.
    #[test]
    #[should_panic(expected = "descriptor option")]
    fn should_panic_is_a_descriptor_option() {
        panic!("descriptor option");
    }

    // `ignore` marks a descriptor to be skipped unless the harness is asked to
    // include it: `cargo test -- --ignored`.
    #[test]
    #[ignore = "only runs when the harness is passed --ignored"]
    fn ignored_tests_only_run_with_the_ignored_flag() {
        assert_eq!(1 + 1, 2);
    }
}
