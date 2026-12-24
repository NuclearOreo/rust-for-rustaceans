//! # The Cost of Procedural Macros
//!
//! > Before we talk about when each of the different procedural macro types is
//! > appropriate, it’s worth discussing why you may want to think twice before
//! > you reach for a procedural macro—namely, increased compile time.
//!
//! > Procedural macros can significantly increase compile times for two main
//! > reasons. The first is that they tend to bring with them some pretty heavy
//! > dependencies. For example, the `syn` crate, which provides a parser for
//! > Rust token streams that makes the experience of writing procedural macros
//! > much easier, can take tens of seconds to compile with all features
//! > enabled. You can (and should) mitigate this by disabling features you do
//! > not need and compiling your procedural macros in debug mode rather than
//! > release mode. Code often compiles several times faster in debug mode, and
//! > for most procedural macros, you won’t even notice the difference in
//! > execution time.
//!
//! > The second reason why procedural macros increase compile time is that
//! > they make it easy for you to generate a lot of code without realizing it.
//! > While the macro saves you from having to actually type the generated code,
//! > it does not save the compiler from having to parse, compile, and optimize
//! > it. As you use more procedural macros, that generated boilerplate adds
//! > up, and it can bloat your compile times.
//!
//! > That said, the actual execution time of procedural macros is rarely a
//! > factor in overall compile time. ... That said, if your procedural macro is
//! > particularly involved, you may end up with your compiles spending a
//! > significant chunk of execution time on your procedural macro code, which
//! > is worth keeping an eye out for!
//!
//! The crate that defines a procedural macro needs a manifest like this; this
//! study crate adds none of these dependencies:
//!
//! ```toml
//! [lib]
//! proc-macro = true
//!
//! [dependencies]
//! syn = { version = "2", default-features = false, features = ["derive"] }
//! ```
//!
//! The model below is a toy compile-time bill, not a benchmark. It only
//! encodes the book's three relative claims: feature count and release mode
//! raise dependency cost, generated items raise generated-code cost, and macro
//! execution is usually small unless the macro is unusually involved.

/// A toy estimate of the compile-time components of a procedural macro.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CompileCost {
    /// Cost of compiling the macro crate's dependencies.
    pub dependency: u32,
    /// Cost of running the macro's own code during expansion.
    pub expansion_runtime: u32,
    /// Cost of parsing, compiling, and optimizing the generated code.
    pub generated_code: u32,
}

impl CompileCost {
    /// The total estimated compile cost.
    pub fn total(self) -> u32 {
        self.dependency
            .saturating_add(self.expansion_runtime)
            .saturating_add(self.generated_code)
    }
}

/// Estimates the compile-time bill from feature count, build profile,
/// generated item count, and macro work units.
pub fn estimate_compile_cost(
    syn_features: u32,
    debug_build: bool,
    generated_items: usize,
    macro_work_units: u32,
) -> CompileCost {
    let feature_factor = if debug_build { 2 } else { 8 };
    let generated = u32::try_from(generated_items).unwrap_or(u32::MAX);
    CompileCost {
        dependency: syn_features.saturating_mul(feature_factor),
        expansion_runtime: macro_work_units,
        generated_code: generated.saturating_mul(3),
    }
}

/// Disabling unneeded `syn` features and compiling the macro crate in debug
/// mode both lower the dependency cost.
pub fn heavy_dependencies_and_release_build_cost_more() {
    let lean = estimate_compile_cost(2, true, 1, 10);
    let full = estimate_compile_cost(20, false, 1, 10);
    assert!(full.dependency > lean.dependency);
    assert!(full.total() > lean.total());

    let debug = estimate_compile_cost(10, true, 0, 0);
    let release = estimate_compile_cost(10, false, 0, 0);
    assert!(debug.dependency < release.dependency);
    assert_eq!(debug.dependency * 4, release.dependency);
}

/// One small macro invocation can emit hundreds of items, and the compiler
/// still has to parse, compile, and optimize all of them.
pub fn generated_code_bloat_scales_with_expansion() {
    let one = estimate_compile_cost(0, true, 1, 1);
    let many = estimate_compile_cost(0, true, 500, 1);
    assert!(many.generated_code > one.generated_code * 100);
    assert!(many.total() > one.total());
}

/// Expansion runtime is normally a small fraction of the bill, but an
/// involved macro can become a significant chunk of compile time.
pub fn expansion_runtime_is_usually_small_but_can_dominate() {
    let typical = estimate_compile_cost(5, true, 10, 2);
    assert!(typical.expansion_runtime * 10 < typical.total());

    let involved = estimate_compile_cost(5, true, 10, 10_000);
    assert!(involved.expansion_runtime > involved.dependency + involved.generated_code);
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn heavy_dependencies_and_release_build_cost_more_runs() {
        heavy_dependencies_and_release_build_cost_more();
    }

    #[test]
    fn generated_code_bloat_scales_with_expansion_runs() {
        generated_code_bloat_scales_with_expansion();
    }

    #[test]
    fn expansion_runtime_is_usually_small_but_can_dominate_runs() {
        expansion_runtime_is_usually_small_but_can_dominate();
    }
}
