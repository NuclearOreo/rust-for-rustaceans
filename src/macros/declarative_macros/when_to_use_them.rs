//! # When to Use Them
//!
//! > Declarative macros are primarily useful when you find yourself writing
//! > the same code over and over, and you’d like to, well, not do that.
//! > They’re best suited for fairly mechanical replacements—if you’re aiming
//! > to do fancy code transformations or lots of code generation, procedural
//! > macros are likely a better fit.
//!
//! > I most frequently use declarative macros in cases where I find myself
//! > writing repetitive and structurally similar code, such as in tests and
//! > trait implementations.
//!
//! > If you ever find yourself wondering if you should use generics or a
//! > declarative macro, you should use generics. Generics are generally more
//! > ergonomic than macros and integrate much better with other constructs in
//! > the language. Consider this rule of thumb: if your code changes based on
//! > type, use generics; otherwise, use macros.

/// The shared test body that Listing 7-1 repeats once per type and
/// configuration. Returns the observed value so callers can assert on it.
pub fn test_inner<T: Copy + Into<i128>>(init: T, frobnify: bool) -> i128 {
    let value: i128 = init.into();
    if frobnify { value + 1 } else { value }
}

// Listing 7-2: each `$t as $name` directive expands into a module with two
// tests, one frobnified and one not. The generated modules are the point of
// the macro, so these are real `#[test]` functions rather than a demo fn.
macro_rules! test_battery {
    ($($t:ty as $name:ident),*) => {
        $(
            #[cfg(test)]
            mod $name {
                use super::test_inner;

                #[test]
                fn frobnified() {
                    assert_eq!(test_inner::<$t>(1, true), 2);
                }

                #[test]
                fn unfrobnified() {
                    assert_eq!(test_inner::<$t>(1, false), 1);
                }
            }
        )*
    };
}

test_battery! {
    u8 as u8_tests,
    i128 as i128_tests
}

/// Listing 7-1: the repetitive testing code that Listing 7-2's `test_battery!`
/// macro replaces. Each type and configuration needs its own call.
pub fn listing_7_1_repetitive_test_configurations() {
    assert_eq!(test_inner(1u8, true), 2);
    assert_eq!(test_inner(1u8, false), 1);
    assert_eq!(test_inner(1i128, true), 2);
    assert_eq!(test_inner(1i128, false), 1);
}

/// The local stand-in for the book's hypothetical invented `Clone` trait.
///
/// Listing 7-3 says "Let’s imagine you invented the `Clone` trait and want to
/// implement it for all the `Copy` types in the standard library." In a real
/// crate we cannot implement the standard `Clone` for a foreign primitive like
/// `bool`:
///
/// ```compile_fail,E0117
/// impl Clone for bool {
///     fn clone(&self) -> Self { *self }
/// }
/// ```
///
/// A blanket `impl<T: Copy> CloneFromCopy for T` would avoid the enumeration
/// but prevents any explicit implementation for a `Copy` type, because the two
/// impls overlap:
///
/// ```compile_fail,E0119
/// trait CloneFromCopy {
///     fn clone_from_copy(&self) -> Self;
/// }
///
/// impl<T: Copy> CloneFromCopy for T {
///     fn clone_from_copy(&self) -> Self { *self }
/// }
///
/// #[derive(Copy, Clone)]
/// struct Meters(u32);
///
/// impl CloneFromCopy for Meters {
///     fn clone_from_copy(&self) -> Self { *self }
/// }
/// ```
///
/// The macro therefore enumerates the types, so a `Copy` type that was not
/// listed (`u16`) has no implementation at all:
///
/// ```compile_fail,E0599
/// use rust_for_rustaceans::macros::declarative_macros::when_to_use_them::CloneFromCopy;
///
/// let _ = 1u16.clone_from_copy();
/// ```
pub trait CloneFromCopy {
    /// Copies the value out of `&self`, like `Clone::clone` does for a `Copy`
    /// type.
    fn clone_from_copy(&self) -> Self;
}

// Listing 7-3: implement the local trait for each listed type in one fell
// swoop. This is the mechanical repetition declarative macros are good at.
macro_rules! clone_from_copy {
    ($($t:ty),*) => {
        $(
            impl CloneFromCopy for $t {
                fn clone_from_copy(&self) -> Self { *self }
            }
        )*
    };
}

clone_from_copy![bool, f32, f64, u8, i8];

/// Listing 7-3 in action: the macro installed the impl for every enumerated
/// type.
pub fn listing_7_3_clone_from_copy_for_enumerated_types() {
    let copied_bool = true.clone_from_copy();
    assert!(copied_bool);
    assert_eq!(3.5_f32.clone_from_copy().to_bits(), 3.5_f32.to_bits());
    assert_eq!(3.5_f64.clone_from_copy().to_bits(), 3.5_f64.to_bits());
    assert_eq!(7u8.clone_from_copy(), 7);
    assert_eq!((-7i8).clone_from_copy(), -7);
}

/// A newtype that the generic function below accepts without being edited.
#[derive(Debug, Clone, Copy)]
pub struct Wrapper(pub i128);

impl From<Wrapper> for i128 {
    fn from(wrapper: Wrapper) -> Self {
        wrapper.0
    }
}

/// Doubles any type that can be copied and converted into `i128`.
///
/// > if your code changes based on type, use generics; otherwise, use macros.
///
/// A new type like [`Wrapper`] works here without touching the function; a
/// macro would be the wrong tool because the behavior depends only on the
/// type.
pub fn doubled_with_generics<T: Copy + Into<i128>>(value: T) -> i128 {
    value.into() * 2
}

/// The rule of thumb demonstrated: generics absorb a new type, while the
/// macros above handle code that is structurally repeated, not type-driven.
pub fn generics_change_with_type_whereas_macros_change_code() {
    assert_eq!(doubled_with_generics(1u8), 2);
    assert_eq!(doubled_with_generics(-2i8), -4);
    assert_eq!(doubled_with_generics(3i128), 6);
    assert_eq!(doubled_with_generics(Wrapper(21)), 42);
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn listing_7_1_repetitive_test_configurations_runs() {
        listing_7_1_repetitive_test_configurations();
    }

    #[test]
    fn listing_7_3_clone_from_copy_for_enumerated_types_runs() {
        listing_7_3_clone_from_copy_for_enumerated_types();
    }

    #[test]
    fn generics_change_with_type_whereas_macros_change_code_runs() {
        generics_change_with_type_whereas_macros_change_code();
    }
}
