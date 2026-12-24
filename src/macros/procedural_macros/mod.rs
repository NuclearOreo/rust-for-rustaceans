//! # Procedural Macros
//!
//! > You can think of a procedural macro as a combination of a parser and code
//! > generation, where you write the glue code in between. At a high level,
//! > with procedural macros, the compiler gathers the sequence of input tokens
//! > to the macro and runs your program to figure out what tokens to replace
//! > them with.
//!
//! > Procedural macros are so called because you define _how_ to generate code
//! > given some input tokens rather than just writing what code gets generated.
//! > There are very few smarts involved on the compiler’s side—as far as it is
//! > aware, the procedural macro is more or less a source code preprocessor
//! > that may replace code arbitrarily. The requirement that your input can be
//! > parsed as a stream of Rust tokens still holds, but that’s about it!
//!
//! This section's modules:
//!
//! | Module | Book subsection | What it pins down |
//! | --- | --- | --- |
//! | [`types_of_procedural_macros`] | *Types of Procedural Macros* | function-like, attribute, and derive flavors; what each receives and may emit |
//! | [`the_cost_of_procedural_macros`] | *The Cost of Procedural Macros* | dependency/feature cost, debug builds, generated-code bloat, and expansion runtime |
//! | [`so_you_think_you_want_a_macro`] | *So You Think You Want a Macro* | when to use derive, function-like, and attribute macros; the four attribute use cases |
//! | [`how_do_they_work`] | *How Do They Work?* | `TokenStream`/`TokenTree`, manual construction, `FromStr`, `Display`, `Extend`, Listing 7-7, spans, `compile_error!`, and call-site/mixed-site hygiene |
//!
//! # Dependency-free modeling
//!
//! A real procedural macro must live in its own crate with
//! `[lib] proc-macro = true`, and practical ones usually pull in `syn` and
//! `quote`. This study crate is a single dependency-free library package, so
//! the section models the compiler API in [`token_model`]: a local
//! [`TokenStream`](token_model::TokenStream), [`TokenTree`](token_model::TokenTree),
//! [`Span`](token_model::Span), `Display`, `FromStr`, and `Extend` implementation.
//! The three macro flavors are modeled as ordinary functions over those token
//! streams, and Listing 7-7 (`name_as_debug!`) is a real declarative macro so
//! the compiler's span behavior can be exercised directly.

pub mod how_do_they_work;
pub mod so_you_think_you_want_a_macro;
pub mod the_cost_of_procedural_macros;
pub mod token_model;
pub mod types_of_procedural_macros;
