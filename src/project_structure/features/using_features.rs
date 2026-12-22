//! # Features — Using Features in Your Crate
//!
//! > When using features, you need to make sure your code uses a dependency only
//! > if it is available. And if your feature enables a particular component, you
//! > need to make sure that if the feature isn't enabled, the component is not
//! > included.
//!
//! > You achieve this using _conditional compilation_, which lets you use
//! > annotations to give conditions under which a particular piece of code
//! > should or should not be compiled. Conditional compilation is primarily
//! > expressed using the `#[cfg]` attribute. There is also the closely related
//! > `cfg!` macro, which lets you change runtime behavior based on similar
//! > conditions. ... the most basic form is
//! > `#[cfg(feature = "some-feature")]`, which makes it so that the next “thing”
//! > in the source code is compiled only if the `some-feature` feature is
//! > enabled. Similarly, `if cfg!(feature = "some-feature")` is equivalent to
//! > `if true` only if the `derive` feature is enabled (and `if false`
//! > otherwise).
//!
//! > The `#[cfg]` attribute is used more often than the `cfg!` macro, because the
//! > macro modifies runtime behavior based on the feature, which can make it
//! > difficult to ensure that features are additive. You can place `#[cfg]` in
//! > front of certain Rust _items_—such as functions and type definitions, `impl`
//! > blocks, modules, and `use` statements—as well as on certain other constructs
//! > like struct fields, function arguments, and statements. The `#[cfg]`
//! > attribute can't go just anywhere, though; where it can appear is carefully
//! > restricted by the Rust language team so that conditional compilation can't
//! > cause situations that are too strange and hard to debug.
//!
//! An attribute on an expression is one of the places `#[cfg]` is not allowed:
//!
//! ```compile_fail,E0658
//! fn main() {
//!     let x = #[cfg(feature = "extra-component")] 5;
//!     let _ = x;
//! }
//! ```
//!
//! # Public API and additivity
//!
//! > Remember that modifying certain public parts of your API may inadvertently
//! > make a feature nonadditive, which in turn may make it impossible for some
//! > users to compile your crate. You can often use the rules for backward
//! > compatible changes as a rule of thumb here—for example, if you make an enum
//! > variant or a public struct field conditional upon a feature, then that type
//! > must also be annotated with `#[non_exhaustive]`. Otherwise, a dependent
//! > crate that does not have the feature enabled may no longer compile if the
//! > feature is added due to some second crate in the dependency tree.
//!
//! Every public item in this module either stays put in all feature
//! combinations or is added behind a feature: [`BaseType`] is always present,
//! the `extra-component` items add a module, a type, a function, a re-export and
//! a `Default` impl, and `extra-behavior` adds an inherent method. The one
//! conditional public field is on [`StudyConfig`], which is `#[non_exhaustive]`
//! for exactly that reason.

// ---------------------------------------------------------------------------
// Always-present base API
// ---------------------------------------------------------------------------

/// The base capability: always present, whatever features are enabled.
#[derive(Debug, PartialEq, Eq)]
pub struct BaseType {
    /// How many slots the type provides.
    pub slots: usize,
}

impl BaseType {
    /// Creates a base value with the requested number of slots.
    pub fn new(slots: usize) -> Self {
        Self { slots }
    }
}

/// `extra-component` adds this trait impl; it does not change [`BaseType::new`]
/// or remove anything from the base API.
#[cfg(feature = "extra-component")]
impl Default for BaseType {
    fn default() -> Self {
        Self::new(4)
    }
}

// ---------------------------------------------------------------------------
// `#[cfg]` on a module, type, function, impl, and `use`
// ---------------------------------------------------------------------------

/// The additional component, compiled only when `extra-component` is enabled.
#[cfg(feature = "extra-component")]
pub mod component {
    /// An additional component only present with `extra-component`.
    ///
    /// ```
    /// use rust_for_rustaceans::project_structure::features::using_features::ExtraComponent;
    ///
    /// assert_eq!(ExtraComponent::new().slots, 4);
    /// ```
    #[derive(Debug, PartialEq, Eq)]
    pub struct ExtraComponent {
        /// How many slots the component provides.
        pub slots: usize,
    }

    impl ExtraComponent {
        /// Creates the component with four slots.
        pub fn new() -> Self {
            Self { slots: 4 }
        }
    }

    impl Default for ExtraComponent {
        fn default() -> Self {
            Self::new()
        }
    }

    /// The component's label.
    pub fn label() -> &'static str {
        "extra-component"
    }
}

/// `#[cfg]` on a `use` statement: the re-export names exist only with the
/// feature, so the feature adds names to the public API rather than moving
/// them.
#[cfg(feature = "extra-component")]
pub use self::component::{ExtraComponent, label as component_label};

/// `#[cfg]` on a function definition: this function exists only with
/// `extra-component`.
///
/// ```
/// use rust_for_rustaceans::project_structure::features::using_features::extra_component_only;
///
/// assert_eq!(extra_component_only(), "extra-component");
/// ```
#[cfg(feature = "extra-component")]
pub fn extra_component_only() -> &'static str {
    component_label()
}

/// Without `extra-component`, the function does not exist in the first place:
///
/// ```compile_fail,E0432
/// use rust_for_rustaceans::project_structure::features::using_features::extra_component_only;
/// ```
#[cfg(not(feature = "extra-component"))]
pub fn without_extra_component_the_function_is_absent() {}

/// `extra-behavior` adds an inherent method on the always-present [`BaseType`]:
///
/// ```
/// use rust_for_rustaceans::project_structure::features::using_features::BaseType;
///
/// assert_eq!(BaseType::new(3).augmented(), 6);
/// ```
#[cfg(feature = "extra-behavior")]
impl BaseType {
    /// An extra method that only exists with `extra-behavior`.
    pub fn augmented(&self) -> usize {
        self.slots * 2
    }
}

/// Without `extra-behavior` (the default build), the method is not on the type:
///
/// ```compile_fail,E0599
/// use rust_for_rustaceans::project_structure::features::using_features::BaseType;
///
/// let _ = BaseType::new(1).augmented();
/// ```
#[cfg(not(feature = "extra-behavior"))]
pub fn without_extra_behavior_the_method_is_absent() {}

// ---------------------------------------------------------------------------
// `cfg!` augmenting runtime behavior
// ---------------------------------------------------------------------------

/// > There is also the closely related `cfg!` macro, which lets you change
/// > runtime behavior based on similar conditions.
///
/// > The `#[cfg]` attribute is used more often than the `cfg!` macro, because
/// > the macro modifies runtime behavior based on the feature, which can make it
/// > difficult to ensure that features are additive.
///
/// This doubles the value under `extra-behavior` while leaving the function's
/// signature untouched — the augmented-behavior form the book warns about.
pub fn cfg_macro_augments_behavior(base: usize) -> usize {
    if cfg!(feature = "extra-behavior") {
        base * 2
    } else {
        base
    }
}

// ---------------------------------------------------------------------------
// `#[cfg]` on function arguments and statements
// ---------------------------------------------------------------------------

/// A private helper with a feature-gated argument. Private callers know to
/// change their call when the argument appears.
fn gated_argument(base: usize, #[cfg(feature = "extra-component")] extra: usize) -> usize {
    let total = base;
    #[cfg(feature = "extra-component")]
    let total = total + extra;
    total
}

// ---------------------------------------------------------------------------
// Conditional struct field + `#[non_exhaustive]`
// ---------------------------------------------------------------------------

/// > if you make an enum variant or a public struct field conditional upon a
/// > feature, then that type must also be annotated with `#[non_exhaustive]`.
///
/// `label` is conditional on `extra-component`, so the whole struct is
/// `#[non_exhaustive]`: downstream code cannot construct it with a struct
/// literal no matter which feature set won the union.
///
/// ```compile_fail,E0639
/// use rust_for_rustaceans::project_structure::features::using_features::StudyConfig;
///
/// let _ = StudyConfig { level: 0 };
/// ```
///
/// The constructor is the stable way in:
///
/// ```
/// use rust_for_rustaceans::project_structure::features::using_features::StudyConfig;
///
/// let config = StudyConfig::new(2);
/// assert_eq!(config.level, 2);
/// ```
#[non_exhaustive]
pub struct StudyConfig {
    /// Always present.
    pub level: u8,
    /// Present only when `extra-component` is enabled.
    #[cfg(feature = "extra-component")]
    pub label: &'static str,
}

impl StudyConfig {
    /// Builds a config; the extra field is filled only when its feature is on.
    pub fn new(level: u8) -> Self {
        Self {
            level,
            #[cfg(feature = "extra-component")]
            label: "extra",
        }
    }

    /// Describes the config with `#[cfg]` on statements: the extra block
    /// disappears completely when its feature is off.
    pub fn description(&self) -> String {
        let mut description = format!("level={}", self.level);
        #[cfg(feature = "extra-component")]
        {
            description.push_str(" label=");
            description.push_str(self.label);
        }
        description
    }
}

// ---------------------------------------------------------------------------
// Demos
// ---------------------------------------------------------------------------

/// > Similarly, `if cfg!(feature = "some-feature")` is equivalent to `if true`
/// > only if the feature is enabled (and `if false` otherwise).
///
/// `cfg!` is resolved to a boolean literal at compile time, so the branch taken
/// follows the feature set Cargo compiled this crate with.
pub fn cfg_macro_is_a_compile_time_bool() {
    let expected = if cfg!(feature = "extra-behavior") {
        42
    } else {
        21
    };
    assert_eq!(cfg_macro_augments_behavior(21), expected);
}

/// > You can place `#[cfg]` in front of ... function arguments, and statements.
///
/// The private helper's argument list and body change with `extra-component`,
/// and its caller picks the matching call with a statement-level `#[cfg]`.
pub fn cfg_can_gate_arguments_and_statements() {
    #[cfg(feature = "extra-component")]
    let total = gated_argument(1, 2);
    #[cfg(not(feature = "extra-component"))]
    let total = gated_argument(1);

    let expected = if cfg!(feature = "extra-component") {
        3
    } else {
        1
    };
    assert_eq!(total, expected);
}

/// > features can add to the functionality of the crate, but they shouldn't
/// > generally do things like remove modules or replace types or function
/// > signatures.
///
/// Whatever the feature set, the base type and constructor work; the extra
/// component's items only ever add to them. A conditional public field lives on
/// [`StudyConfig`], whose `#[non_exhaustive]` keeps its struct literal out of
/// the contract.
pub fn features_only_add_capabilities() {
    let base = BaseType::new(3);
    assert_eq!(base.slots, 3);

    let config = StudyConfig::new(2);
    assert_eq!(config.level, 2);

    #[cfg(feature = "extra-component")]
    {
        assert_eq!(extra_component_only(), "extra-component");
        assert_eq!(component_label(), "extra-component");
        assert_eq!(BaseType::default(), BaseType::new(4));
        assert_eq!(ExtraComponent::new().slots, 4);
        assert_eq!(config.description(), "level=2 label=extra");
    }
    #[cfg(not(feature = "extra-component"))]
    assert_eq!(config.description(), "level=2");

    #[cfg(feature = "extra-behavior")]
    assert_eq!(base.augmented(), 6);
}

/// `extra-component` really adds a component module, a type, a function, a
/// re-export, and a `Default` impl instead of replacing base items.
#[cfg(feature = "extra-component")]
pub fn extra_component_adds_items_and_an_impl() {
    assert_eq!(component::label(), "extra-component");
    assert_eq!(component_label(), component::label());
    assert_eq!(extra_component_only(), component::label());
    assert_eq!(ExtraComponent::new().slots, 4);
    assert_eq!(BaseType::default(), BaseType::new(4));
}

/// `extra-behavior` adds a method to the existing type without changing the
/// type or its constructor.
#[cfg(feature = "extra-behavior")]
pub fn extra_behavior_adds_an_inherent_method() {
    let base = BaseType::new(3);
    assert_eq!(base.slots, 3);
    assert_eq!(base.augmented(), 6);
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn cfg_macro_is_a_compile_time_bool_runs() {
        cfg_macro_is_a_compile_time_bool();
    }

    #[test]
    fn cfg_can_gate_arguments_and_statements_runs() {
        cfg_can_gate_arguments_and_statements();
    }

    #[test]
    fn features_only_add_capabilities_runs() {
        features_only_add_capabilities();
    }

    #[cfg(feature = "extra-component")]
    #[test]
    fn extra_component_adds_items_and_an_impl_runs() {
        extra_component_adds_items_and_an_impl();
    }

    #[cfg(feature = "extra-behavior")]
    #[test]
    fn extra_behavior_adds_an_inherent_method_runs() {
        extra_behavior_adds_an_inherent_method();
    }
}
