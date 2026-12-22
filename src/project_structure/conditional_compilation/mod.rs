//! # Conditional Compilation
//!
//! > Most Rust code you write is universal—it’ll work the same regardless of
//! > what CPU or operating system it runs on. But sometimes you’ll have to do
//! > something special to get the code to work on Windows, on ARM chips, or when
//! > compiled against a particular platform application binary interface (ABI).
//! > Or maybe you want to write an optimized version of a particular function
//! > when a given CPU instruction is available, or disable some slow but
//! > uninteresting setup code when running in a continuous integration (CI)
//! > environment. To cater to cases like these, Rust provides mechanisms for
//! > _conditional compilation_ , in which a particular segment of code is
//! > compiled only if certain conditions are true of the compilation environment.
//!
//! > We denote conditional compilation with the `cfg` keyword ... It usually
//! > appears in the form of the `#[cfg(condition)]` attribute, which says to
//! > compile the next item only if `condition` is true. Rust also has
//! > `#[cfg_attr(condition, attribute)]` , which is compiled as `#[attribute]` if
//! > `condition` holds and is a no-op otherwise. You can also evaluate a `cfg`
//! > condition as a Boolean expression using the `cfg! (condition)` macro.
//!
//! > Every `cfg` construct takes a single condition made up of options, like
//! > `feature = "some-feature"` , and the combinators `all` , `any` , and `not` ,
//! > which do what you would probably expect. Options are either simple names,
//! > like `unix` , or key/value pairs like those used by feature conditions.
//!
//! The section's topics become the modules here:
//!
//! | Module | Book topic | What it pins down |
//! | --- | --- | --- |
//! | [`options`] | the six option categories, plus `#[cfg_attr]` and `cfg!` | feature, operating-system (`target_os`, `target_family`, `unix`/`windows`), context (`test`, `debug_assertions`), tool (`miri`), architecture (`target_arch`, `target_endian`, `target_pointer_width`), and compiler (`target_env`) options; `[cfg_attr]` expanding an attribute only when its condition holds |
//! | [`dependencies`] | Listing 5-9, *Conditional dependencies* | `[target.'cfg(...)'.dependencies]`; dependency tables are evaluated early, so feature and context options are unavailable while target, architecture, tool, and custom options work |
//! | [`custom_options`] | adding `--cfg=ci` via `RUSTFLAGS` | a custom cfg is declared for check-cfg, then branches between `cfg(ci)` and `cfg(not(ci))`; verified under both normal and `RUSTFLAGS='--cfg=ci'` builds |
//!
//! The first two sections first mention features in *Features*; this section is
//! about the full condition grammar and the environment options beyond features.
//! `#[cfg_attr(miri, ignore)]` is attached to one test as the book's tool-option
//! example; Miri is not installed here, so the attribute is inert in ordinary
//! test runs.

pub mod custom_options;
pub mod dependencies;
pub mod options;
