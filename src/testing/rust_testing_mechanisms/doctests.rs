//! # Doctests
//!
//! > Rust code snippets in documentation comments are automatically run as test
//! > cases. These are commonly referred to as _doctests_. Because doctests
//! > appear in the public documentation of your crate, and users are likely to
//! > mimic what they contain, they are run as integration tests. This means
//! > that the doctests don’t have access to private fields and methods, and
//! > `test` is not set on the main crate’s code. Each doctest is compiled as
//! > its own dedicated crate and is run in isolation, just as if the user had
//! > copy-pasted the doctest into their own program.
//!
//! > Behind the scenes, the compiler performs some preprocessing on doctests to
//! > make them more concise. Most importantly, it automatically adds an
//! > `fn main` around your code. ...
//!
//! > You can opt out of this auto-wrapping by defining your own `fn main` in
//! > the doctest. ...
//!
//! > To use the `?` operator in your doctest, you don’t normally have to use a
//! > custom `main` function as `rustdoc` includes some heuristics to set the
//! > return type to `Result<(), impl Debug>` if your code looks like it makes
//! > use of `?` (for example, if it ends with `Ok(())`). If type inference
//! > gives you a hard time about the error type for the function, you can
//! > disambiguate it by changing the last line of the doctest to be explicitly
//! > typed, like this: `Ok::<(), T>(())`.
//!
//! > Doctests have a number of additional features that come in handy as you
//! > write documentation for more complex interfaces. The first is the ability
//! > to hide individual lines. If you prefix a line of a doctest with a `#`,
//! > that line is included when the doctest is compiled and run, but it is not
//! > included in the code snippet generated in the documentation.
//!
//! > Much like `#[test]` functions, doctests also support attributes that
//! > modify how the doctest is run. These attributes go immediately after the
//! > triple-backtick used to denote a code block, and multiple attributes can
//! > be separated by commas. Like with test functions, you can specify the
//! > `should_panic` attribute ... or `ignore` ... You can also use the
//! > `no_run` attribute to indicate that a given doctest should compile but
//! > should not be run.
//!
//! > The attribute `compile_fail` tells `rustdoc` that the code in the
//! > documentation example should not compile. ... `compile_fail` is a fairly
//! > crude tool in that it gives no indication of _why_ the code does not
//! > compile. ... If you need more fine-grained tests for compilation errors,
//! > such as when developing macros, take a look at the `trybuild` crate.

/// Completely frobnifies a number through I/O. (Listing 6-5 adapted)
///
/// In this first example we hide the value generation.
/// ```
/// # use rust_for_rustaceans::testing::rust_testing_mechanisms::doctests::frobnify;
/// # let unfrobnified_number = 0;
/// # let already_frobnified = 1;
/// assert!(frobnify(unfrobnified_number).is_ok());
/// assert!(frobnify(already_frobnified).is_err());
/// ```
///
/// Here's an example that uses `?` on multiple types
/// and thus needs to declare the concrete error type,
/// but we don't want to distract the user with that.
/// We also hide the `use` that brings the function into scope.
/// ```
/// # use rust_for_rustaceans::testing::rust_testing_mechanisms::doctests::frobnify;
/// frobnify("0".parse()?)?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// You could even replace an entire block of code completely,
/// though use this _very_ sparingly:
/// ```
/// # /*
/// let i = ...;
/// # */
/// # use rust_for_rustaceans::testing::rust_testing_mechanisms::doctests::frobnify;
/// # let i = 42;
/// frobnify(i)?;
/// # Ok::<(), std::io::Error>(())
/// ```
pub fn frobnify(i: usize) -> std::io::Result<()> {
    if i.is_multiple_of(2) {
        Ok(())
    } else {
        Err(std::io::Error::other("already frobnified"))
    }
}

/// Adds two numbers, with a doctest auto-wrapped in an implicit `main`.
///
/// ```
/// # use rust_for_rustaceans::testing::rust_testing_mechanisms::doctests::add;
/// let sum = add(2, 3);
/// assert_eq!(sum, 5);
/// ```
///
/// The auto-wrapping can be opted out of by defining an explicit `fn main`
/// (useful for an async `main` or when the example adds modules):
///
/// ```
/// mod helper {
///     pub fn double(x: u32) -> u32 {
///         x * 2
///     }
/// }
///
/// fn main() {
///     assert_eq!(helper::double(21), 42);
/// }
/// ```
pub fn add(a: u32, b: u32) -> u32 {
    a + b
}

/// Doctests are integration tests: they are compiled as their own crate against
/// this library built without `cfg(test)`.
///
/// ```
/// use rust_for_rustaceans::testing::rust_testing_mechanisms::test_harness::library_compiled_with_cfg_test;
///
/// assert!(!library_compiled_with_cfg_test());
/// assert!(!cfg!(test));
/// ```
pub fn doctests_are_integration_tests() {}

/// Doctest attributes go right after the opening fence.
///
/// A `should_panic` doctest runs and must panic:
///
/// ```should_panic
/// panic!("expected panic");
/// ```
///
/// A `no_run` doctest is compiled but not executed — if it were run, this
/// panic would fail the suite:
///
/// ```no_run
/// panic!("compiled, never run");
/// ```
///
/// An `ignore` doctest is skipped unless `cargo test -- --ignored` is passed:
///
/// ```ignore
/// fn main() {
///     // Harmless so running with `--ignored` also passes.
///     assert_eq!(1 + 1, 2);
/// }
/// ```
pub fn doctest_attributes() {}

/// A non-`Send` type used by Listing 6-6's `compile_fail` doctest.
///
/// `Rc<()>` is not `Send`, so a function bounded by `T: Send` rejects
/// `NonSend` with `E0277`:
///
/// ```compile_fail,E0277
/// use rust_for_rustaceans::testing::rust_testing_mechanisms::doctests::NonSend;
///
/// fn is_send<T: Send>() {}
/// is_send::<NonSend>();
/// ```
pub struct NonSend(pub std::rc::Rc<()>);

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn frobnify_accepts_even_numbers_only() {
        assert!(frobnify(0).is_ok());
        assert!(frobnify(42).is_ok());
        assert!(frobnify(1).is_err());
    }

    #[test]
    fn add_sums_its_arguments() {
        assert_eq!(add(2, 3), 5);
    }
}
