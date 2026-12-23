//! Integration tests live in `tests/`, and each file is compiled as its own
//! crate linked against the library built without `#[cfg(test)]`.
//!
//! ```sh
//! cargo test --test integration_harness
//! ```
//!
//! This crate sees only `rust_for_rustaceans`'s public interface.

use rust_for_rustaceans::testing::rust_testing_mechanisms::test_harness::library_compiled_with_cfg_test;

#[test]
fn library_is_compiled_without_cfg_test() {
    assert!(!library_compiled_with_cfg_test());
}

#[test]
fn integration_tests_use_the_public_interface() {
    assert_eq!(
        rust_for_rustaceans::testing::rust_testing_mechanisms::doctests::add(2, 2),
        4
    );
}

#[test]
#[should_panic(expected = "descriptor option")]
fn integration_test_accepts_should_panic() {
    panic!("descriptor option");
}
