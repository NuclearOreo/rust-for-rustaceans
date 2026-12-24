//! # How to Write Declarative Macros: Hygiene and Scoping
//!
//! > When we say Rust macros are hygienic, we mean that a declarative macro
//! > (generally) cannot affect variables that aren’t explicitly passed to it. A
//! > trivial example is that if you declare a variable with the name `foo`,
//! > and then call a macro that also defines a variable named `foo`, the
//! > macro’s `foo` is by default not visible at the call site (the place where
//! > the macro is called from). Similarly, macros cannot access variables
//! > defined at the call site (even `self`) unless they are explicitly passed
//! > in.
//!
//! > This hygienic separation does not apply beyond variable identifiers,
//! > however. Declarative macros do share a namespace for types, modules, and
//! > functions with the call site. This means your macro can define new
//! > functions that can be called in the invoking scope, add new implementations
//! > to a type defined elsewhere (and not passed in), introduce a new module
//! > that can then be accessed where the macro was invoked, and so on.
//!
//! > For the macro to truly be reusable, you cannot assume anything about what
//! > types will be in scope at the caller. ... To be on the safe side, make
//! > sure you use fully specified types like `::core::option::Option` or
//! > `::alloc::boxed::Box`. If you specifically need to refer to something in
//! > the crate that defines the macro, use the special metavariable `$crate`.
//! > Avoid using `::std` paths if you can so that the macro will continue to
//! > work in `no_std` crates.
//!
//! > unlike pretty much everything else in Rust, declarative macros exist in
//! > the source code only after they are declared. ... There is one exception
//! > to this odd scoping of macros (formally called _textual scoping_), and
//! > that is if you mark the macro with `#[macro_export]`. That annotation
//! > effectively hoists the macro to the root of the crate and marks it as
//! > `pub` so that it can then be used anywhere in your crate or by your
//! > crate’s dependents.

// Listing 7-5: the macro's own `foo` lives in its own hygiene universe.
macro_rules! let_foo {
    ($x:expr) => {
        let foo = $x;
    };
}

// Listing 7-6: `$i` and `$x` both originate at the call site, so the
// transcriber can assign to the caller's variable.
macro_rules! please_set {
    ($i:ident, $x:expr) => {
        $i = $x;
    };
}

// An identifier passed in as `$name` originates at the call site too, so the
// binding it introduces is visible to the caller.
macro_rules! define_caller_local {
    ($name:ident, $value:expr) => {
        let $name = $value;
    };
}

// Types, modules, and functions are NOT hygienic: this macro adds a function
// and a module directly to the invoking scope.
macro_rules! define_helper {
    ($name:ident) => {
        fn $name() -> u32 {
            7
        }
    };
}

macro_rules! make_module {
    ($name:ident) => {
        mod $name {
            pub fn value() -> u32 {
                11
            }
        }
    };
}

// ... and this macro adds an impl for a type it was never passed.
macro_rules! impl_describe_for_widget {
    () => {
        impl Describe for Widget {
            fn describe(&self) -> &'static str {
                "widget"
            }
        }
    };
}

// Unqualified `Option` resolves in the caller's type namespace; the qualified
// `::core::option::Option` does not.
macro_rules! some_unqualified {
    ($x:expr) => {
        Option::Some($x)
    };
}

macro_rules! some_qualified {
    ($x:expr) => {
        ::core::option::Option::Some($x)
    };
}

/// The trait used by the "implementations are shared with the call site"
/// demo below.
pub trait Describe {
    /// Returns a short description.
    fn describe(&self) -> &'static str;
}

/// A type defined *outside* the macro that the macro still implements
/// [`Describe`] for, without being handed the type as an argument.
pub struct Widget(pub u32);

impl_describe_for_widget!();

/// Listing 7-5: the macro's `let foo = 2;` does not shadow or touch the
/// caller's `foo`, which stays `1`. The book notes the compiler complains that
/// the macro's `foo` is unused; the `#[allow(unused_variables)]` here keeps
/// that expected warning out of the test output without changing the demo.
///
/// The complementary half is that the macro cannot read a caller local it was
/// not passed either, which is `E0425`:
///
/// ```compile_fail,E0425
/// macro_rules! read_caller_x {
///     () => { x + 1 };
/// }
///
/// fn main() {
///     let x = 1;
///     let _ = read_caller_x!();
/// }
/// ```
///
/// Even `self` is unavailable to a macro unless it is passed as an argument:
///
/// ```compile_fail,E0424
/// struct Counter { value: u32 }
///
/// macro_rules! read_self {
///     () => { self.value };
/// }
///
/// impl Counter {
///     fn value(&self) -> u32 { read_self!() }
/// }
/// ```
// `foo` is the book's chosen identifier for Listing 7-5; keep the name.
#[allow(unused_variables, clippy::disallowed_names)]
pub fn listing_7_5_macro_foo_does_not_shadow_caller() {
    let foo = 1;
    let_foo!(2);
    assert_eq!(foo, 1);
}

/// Listing 7-6: `please_set!(x, x + 1)` works because both `x` tokens came
/// from the call site — the `$i:ident` target and the `x` inside `$x:expr`.
pub fn listing_7_6_passed_identifier_rebinds_caller() {
    let mut x = 1;
    please_set!(x, x + 1);
    assert_eq!(x, 2);
}

/// A caller-supplied identifier is shared with the caller even when the macro
/// is the one introducing the `let`:
pub fn passed_identifier_binding_is_visible_to_caller() {
    define_caller_local!(made_by_macro, 41);
    assert_eq!(made_by_macro, 41);
}

/// Unlike locals, functions, modules, and impls created by a macro are visible
/// in the invoking scope: `define_helper!` and `make_module!` introduce items
/// callable right here, and `impl_describe_for_widget!()` (above) implemented
/// [`Describe`] for [`Widget`] without receiving `Widget`.
pub fn macro_defines_functions_modules_and_impls_in_caller_scope() {
    define_helper!(helper);
    assert_eq!(helper(), 7);

    make_module!(generated);
    assert_eq!(generated::value(), 11);

    assert_eq!(Widget(1).describe(), "widget");
}

/// Fully qualified paths protect a reusable macro from a caller that shadows a
/// prelude type. Without shadowing, both macros behave the same:
pub fn qualified_and_unqualified_paths_agree_without_shadowing() {
    assert_eq!(some_unqualified!(7), ::core::option::Option::Some(7));
    assert_eq!(some_qualified!(8), ::core::option::Option::Some(8));
}

/// With a caller-defined `Option` in scope, the unqualified macro resolves to
/// the caller's type because type names are not hygienic, giving `E0599`; the
/// `::core::option::Option` macro is unaffected.
///
/// ```compile_fail,E0599
/// macro_rules! some_unqualified {
///     ($x:expr) => { Option::Some($x) };
/// }
///
/// enum Option<T> {
///     Nope(T),
/// }
///
/// fn main() {
///     let _ = some_unqualified!(1);
/// }
/// ```
pub fn qualified_paths_survive_a_shadowed_prelude_type() -> ::core::option::Option<u32> {
    #[allow(dead_code)]
    enum Option<T> {
        Nope(T),
    }

    some_qualified!(7)
}

/// A marker used by the exported `crate_root_marker!` macro. From inside the
/// macro, `$crate` names this crate even when the macro is expanded in another
/// crate; it points at the same function:
///
/// ```
/// assert_eq!(rust_for_rustaceans::crate_root_marker!(), 42);
/// ```
pub fn crate_marker() -> u32 {
    42
}

// `#[macro_export]` hoists the macro to the crate root, so it is reachable by
// path even before this declaration in the file. It also marks the macro as
// public for dependents, which is what lets the doctest on `crate_marker`
// invoke it from a separate crate.
//
// (This macro is declared near the bottom of the file to prove the hoisting
// claim: the functions below and above use it, even though textual scoping
// would otherwise forbid that.)
#[macro_export]
macro_rules! crate_root_marker {
    () => {
        $crate::macros::declarative_macros::hygiene::crate_marker()
    };
}

/// `#[macro_export]` is the exception to textual scoping: the macro is hoisted
/// to the crate root and usable by path even though its declaration appears
/// later in this file.
pub fn exported_macro_is_hoisted_to_the_crate_root() {
    assert_eq!(crate::crate_root_marker!(), 42);
    assert_eq!(crate_root_marker!(), 42);
}

// Textual scoping in action: a macro defined in `textual_provider` is
// available to the later `textual_consumer` module only because the provider
// module appears first and is marked `#[macro_use]`.
#[macro_use]
mod textual_provider {
    macro_rules! shared_from_provider {
        () => {
            99
        };
    }
}

mod textual_consumer {
    pub fn value() -> u32 {
        shared_from_provider!()
    }
}

// Path-based macro lookup has a different requirement: the macro must be
// re-exported from its module (`pub(crate) use`), but the consuming module can
// then appear *before* the provider in source order.
mod path_consumer_before_provider {
    pub fn value() -> u32 {
        crate::macros::declarative_macros::hygiene::path_provider::path_macro!()
    }
}

mod path_provider {
    macro_rules! path_macro {
        () => {
            5
        };
    }
    pub(crate) use path_macro;
}

/// Macros are textually scoped: a macro must be declared before use in the
/// same module, and a `#[macro_use]` provider module must appear before the
/// consuming module. The positive half is shown here; the failure diagnostics
/// have no `E` code, so they are recorded as text:
///
/// ```text
/// error: cannot find macro `later` in this scope
///  --> src/lib.rs:...
///   |
///   | fn f() { later!(); }
///   |          ^^^^^ consider moving the definition of `later` before this call
///   |
///   = note: a macro with the same name exists, but it appears later
/// ```
///
/// ```text
/// error: cannot find macro `m` in this scope
///   |
///   = help: have you added the `#[macro_use]` on the module/import?
/// ```
///
/// As a separate matter, a `macro_rules!` macro is not reachable by path
/// unless its module re-exports it, which is `E0433`:
///
/// ```compile_fail,E0433
/// mod foo {
///     macro_rules! m { () => { 1 }; }
/// }
///
/// fn main() {
///     let _ = crate::foo::m!();
/// }
/// ```
///
/// `#[macro_export]` is the documented exception (see
/// [`exported_macro_is_hoisted_to_the_crate_root`]).
pub fn textual_scoping_provider_before_consumer() {
    assert_eq!(textual_consumer::value(), 99);
    assert_eq!(path_consumer_before_provider::value(), 5);
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn listing_7_5_macro_foo_does_not_shadow_caller_runs() {
        listing_7_5_macro_foo_does_not_shadow_caller();
    }

    #[test]
    fn listing_7_6_passed_identifier_rebinds_caller_runs() {
        listing_7_6_passed_identifier_rebinds_caller();
    }

    #[test]
    fn passed_identifier_binding_is_visible_to_caller_runs() {
        passed_identifier_binding_is_visible_to_caller();
    }

    #[test]
    fn macro_defines_functions_modules_and_impls_in_caller_scope_runs() {
        macro_defines_functions_modules_and_impls_in_caller_scope();
    }

    #[test]
    fn qualified_and_unqualified_paths_agree_without_shadowing_runs() {
        qualified_and_unqualified_paths_agree_without_shadowing();
    }

    #[test]
    fn qualified_paths_survive_a_shadowed_prelude_type_runs() {
        assert_eq!(
            qualified_paths_survive_a_shadowed_prelude_type(),
            ::core::option::Option::Some(7)
        );
    }

    #[test]
    fn exported_macro_is_hoisted_to_the_crate_root_runs() {
        exported_macro_is_hoisted_to_the_crate_root();
    }

    #[test]
    fn textual_scoping_provider_before_consumer_runs() {
        textual_scoping_provider_before_consumer();
    }
}
