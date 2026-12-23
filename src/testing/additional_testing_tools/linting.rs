//! # Linting
//!
//! > You may not consider a linter’s checks to be tests, but in Rust they
//! > often can be. The Rust linter _clippy_ categorizes a number of its lints
//! > as _correctness_ lints. These lints catch code patterns that compile but
//! > are almost certainly bugs. Some examples are `a = b; b = a` , which fails
//! > to swap `a` and `b` ; `std::mem::forget(t)` , where `t` is a reference;
//! > and `for x in y.next()` , which will iterate only over the first element
//! > in `y`. If you are not running clippy as part of your CI pipeline
//! > already, you probably should be.
//!
//! > Clippy comes with a number of other lints that, while usually helpful,
//! > may be more opinionated than you’d prefer. For example, the
//! > `type_complexity` lint, which is on by default, issues a warning if you
//! > use a particularly involved type in your program ... If some part of your
//! > code erroneously triggers a particular lint, or you just want to allow a
//! > specific instance of it, you can opt out of the lint just for that piece
//! > of code with `#[allow(clippy::name_of_lint)]` .
//!
//! > The Rust compiler also comes with its own set of lints in the form of
//! > warnings, though these are usually more directed toward writing idiomatic
//! > code than checking for correctness. Instead, correctness lints in the
//! > compiler are simply treated as errors (take a look at `rustc -W help` for
//! > a list). ... Some other lints that you may want to get into the habit of
//! > enabling when you start a new project are `missing_docs` and
//! > `missing_debug_implementations` , which warn you if you’ve forgotten to
//! > document any public items in your crate or add `Debug` implementations
//! > for any public types, respectively.

/// The book's `a = b; b = a` "swap": both variables end up holding `b`.
///
/// Clippy's `almost_swapped` correctness lint flags this pair of assignments
/// and suggests `std::mem::swap`. That suggestion would remove the demo, so
/// the lint is allowed with this comment. `unused_assignments` fires because
/// the book's `a = b` overwrites `a` before its original value is read, which
/// is part of what makes the snippet wrong.
#[allow(unused_assignments, clippy::almost_swapped)]
pub fn almost_swapped(mut a: u32, mut b: u32) -> (u32, u32) {
    a = b;
    b = a;
    (a, b)
}

/// The correct swap that clippy's suggestion produces.
pub fn correct_swap(mut a: u32, mut b: u32) -> (u32, u32) {
    std::mem::swap(&mut a, &mut b);
    (a, b)
}

/// `for x in y.next()` iterates at most once: `Iterator::next` returns an
/// `Option`, and `Option` is an iterator over zero or one item.
pub fn next_iterates_only_the_first_item() {
    let mut y = [10, 20, 30].into_iter();
    let seen: Vec<_> = y.next().into_iter().collect();
    assert_eq!(seen, vec![10]);
    // The rest of `y` was never visited.
    assert_eq!(y.collect::<Vec<_>>(), vec![20, 30]);
}

/// `std::mem::forget(t)` where `t` is a reference forgets the borrow, not the
/// value: references have no destructor, and the pointee is left untouched.
///
/// Clippy's `mem_forget` warns about forgetting a reference for exactly this
/// reason. The call is allowed so the behavior can be asserted.
#[allow(forgetting_references, clippy::mem_forget)]
pub fn forgetting_a_reference_leaves_the_value_alive() {
    let value = String::from("still here");
    std::mem::forget(&value);
    assert_eq!(value, "still here");
}

/// `missing_docs`, `missing_debug_implementations`, and `rust_2018_idioms` are
/// the compiler lints the book recommends enabling in a new project.
///
/// This module denies them and still compiles, which proves the public type
/// below is documented and implements `Debug`.
#[deny(missing_docs, missing_debug_implementations)]
pub mod linted {

    /// A public type that implements `Debug` and documents its field.
    #[derive(Debug)]
    pub struct Thing {
        /// A documented public field, required by `missing_docs`.
        pub value: u32,
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn almost_swapped_is_a_bug_while_swap_is_correct() {
        assert_eq!(almost_swapped(1, 2), (2, 2));
        assert_eq!(correct_swap(1, 2), (2, 1));
    }

    #[test]
    fn next_iterates_only_the_first_item_runs() {
        next_iterates_only_the_first_item();
    }

    #[test]
    fn forgetting_a_reference_leaves_the_value_alive_runs() {
        forgetting_a_reference_leaves_the_value_alive();
    }
}
