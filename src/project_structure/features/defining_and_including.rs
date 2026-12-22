//! # Features — Defining and Including Features
//!
//! > Features are defined in _Cargo.toml_. Listing 5-1 shows an example of a
//! > crate named `foo` with a simple feature that enables the optional
//! > dependency `syn`.
//!
//! Listing 5-1: a feature that enables an optional dependency
//!
//! ```toml
//! [package]
//! name = "foo"
//!
//! [features]
//! derive = ["syn"]
//! ```
//!
//! ```toml
//! [dependencies]
//! syn = { version = "1", optional = true }
//! ```
//!
//! > When Cargo compiles this crate, it will not compile the `syn` crate by
//! > default, which reduces compile time (often significantly). The `syn` crate
//! > will be compiled only if a downstream crate needs to use the APIs enabled
//! > by the `derive` feature and explicitly opts in to it. Listing 5-2 shows how
//! > such a downstream crate `bar` would enable the `derive` feature, and thus
//! > include the `syn` dependency.
//!
//! Listing 5-2: enabling a feature of a dependency
//!
//! ```toml
//! [package]
//! name = "bar"
//!
//! [dependencies]
//! foo = { version = "1", features = ["derive"] }
//! ```
//!
//! > Some features are used so frequently that it makes more sense to have a
//! > crate opt out of them rather than in to them. To support this, Cargo allows
//! > you to define a set of default features for a crate. And similarly, it
//! > allows you to opt out of the default features of a dependency. Listing 5-3
//! > shows how `foo` can make its `derive` feature enabled by default, while also
//! > opting out of some of `syn`'s default features and instead enabling only
//! > the ones it needs for the `derive` feature.
//!
//! Listing 5-3: adding and opting out of default features
//!
//! ```toml
//! [package]
//! name = "foo"
//!
//! [features]
//! derive = ["syn"]
//! default = ["derive"]
//! ```
//!
//! ```toml
//! [dependencies.syn]
//! version = "1"
//! default-features = false
//! features = ["derive", "parsing", "printing"]
//! optional = true
//! ```
//!
//! > Here, if a crate depends on `foo` and does not explicitly opt out of the
//! > default features, it will also compile `foo`'s `syn` dependency. In turn,
//! > `syn` will be built with only the three listed features, and no others.
//!
//! # Optional dependencies as features
//!
//! > When you define a feature, the list that follows the equal sign is itself a
//! > list of features. This might, at first, sound a little odd—in Listing 5-3,
//! > `syn` is a dependency, not a feature. It turns out that Cargo makes every
//! > optional dependency a feature with the same name as the dependency. You'll
//! > see this if you try to add a feature with the same name as an optional
//! > dependency; Cargo won't allow it. ... In the meantime, if you want to have
//! > a feature named after a dependency, you can rename the dependency using
//! > `package = ""` to avoid the name collision. The list of features that a
//! > feature enables can also include features of dependencies. For example, you
//! > can write `derive = ["syn/derive"]` to have your `derive` feature enable
//! > the `derive` feature of the `syn` dependency.
//!
//! Chapters 1–7 of this study crate add no dependencies, so the three listings
//! above and the dependency-feature forms stay manifest text. The part that is
//! real here is the feature list: this crate's `Cargo.toml` declares
//! `extra-behavior = ["extra-component"]`, and `extra-behavior` also has the
//! default feature `extra-component` in `default = ["extra-component"]`.
//!
//! ```toml
//! # Illustration of the two dependency forms the book names: an optional
//! # dependency renamed to avoid a feature name collision, and a feature list
//! # reaching into a dependency's own features.
//! [dependencies]
//! syn_dep = { package = "syn", version = "1", optional = true }
//!
//! [features]
//! derive = ["syn_dep", "syn_dep/derive"]
//! ```
//!
//! # Resolving features across dependents
//!
//! > Cargo will compile crate C only once, with _all_ the features that either A
//! > or B requires. That is, it'll take the union of the requested features for
//! > C across A and B.
//!
//! [`RequestedFeatures`] is a model of that resolution rule for one shared
//! dependency. It has no notion of priority or exclusion: two dependents'
//! requests become their union, which is why two mutually exclusive features
//! cannot be resolved into one build.

/// A model of the features two dependents request from one shared dependency.
///
/// > Because of this, it's generally hard to add mutually exclusive features to
/// > Rust crates; chances are that some two dependents will depend on the crate
/// > with different features, and if those features are mutually exclusive, the
/// > downstream crate will fail to build.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RequestedFeatures {
    /// Whether the dependent asked for the `derive` feature.
    pub derive: bool,
    /// Whether the dependent asked for the `extra` feature.
    pub extra: bool,
}

impl RequestedFeatures {
    /// Resolves two dependents' requests the way Cargo does: the union.
    pub fn union(self, other: Self) -> Self {
        Self {
            derive: self.derive || other.derive,
            extra: self.extra || other.extra,
        }
    }
}

// ---------------------------------------------------------------------------
// Demos
// ---------------------------------------------------------------------------

/// > That is, it'll take the union of the requested features for C across A and
/// > B.
///
/// Two dependents asking for different features get both, in either order; the
/// union is symmetric and idempotent, so no dependent's request can win over
/// another's.
pub fn feature_requests_resolve_to_their_union() {
    let crate_a = RequestedFeatures {
        derive: true,
        extra: false,
    };
    let crate_b = RequestedFeatures {
        derive: false,
        extra: true,
    };

    let resolved = crate_a.union(crate_b);
    assert_eq!(
        resolved,
        RequestedFeatures {
            derive: true,
            extra: true,
        }
    );
    assert_eq!(resolved, crate_b.union(crate_a));
    assert_eq!(resolved.union(resolved), resolved);
}

/// > This stems from the principle that if a developer makes a simple change to
/// > their _Cargo.toml_, such as adding a new dependency or enabling a feature,
/// > that shouldn't make their crate stop compiling.
///
/// The feature list in this crate's `Cargo.toml` is
/// `extra-behavior = ["extra-component"]`; Cargo implements the list as an
/// implication: whenever `extra-behavior` is compiled in, so is
/// `extra-component`. Checking the implication holds in every feature
/// combination is the manifest-side half of additivity.
// `cfg!` expands to a constant, so the assertion is deliberately about a
// compile-time fact; clippy's constant-assertion lint is not the point here.
#[allow(clippy::assertions_on_constants)]
pub fn a_feature_list_enables_the_features_it_names() {
    assert!(
        !cfg!(feature = "extra-behavior") || cfg!(feature = "extra-component"),
        "`extra-behavior` lists `extra-component`, so Cargo must enable both"
    );
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn feature_requests_resolve_to_their_union_runs() {
        feature_requests_resolve_to_their_union();
    }

    #[test]
    fn a_feature_list_enables_the_features_it_names_runs() {
        a_feature_list_enables_the_features_it_names();
    }
}
