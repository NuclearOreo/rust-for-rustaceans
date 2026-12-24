//! Chapter 7 — *Macros*.
//!
//! > Macros are, in essence, a tool for making the compiler write code for
//! > you. ... You give the compiler a formula for generating code given some
//! > input parameters, and the compiler replaces every invocation of the macro
//! > with the result of running through the formula. You can think of macros as
//! > automatic code substitution where you get to define the rules for the
//! > substitution.
//!
//! > Rust’s macros come in many different shapes and sizes to make it easy to
//! > implement many different forms of code generation. The two primary types
//! > are _declarative_ macros and _procedural_ macros, and we will explore both
//! > of them in this chapter.
//!
//! > Programmers coming from C-based languages may be used to the unholy land
//! > of C and C++ where you can use `#define` to change each `true` to `false`,
//! > or to remove all occurrences of the `else` keyword. ... Macros in Rust are
//! > far from the Wild West of C macros. They follow (mostly) well-defined
//! > rules and are fairly misuse-resistant.
//!
//! The chapter's sections:
//!
//! | Section | Directory | Status |
//! | --- | --- | --- |
//! | *Declarative Macros* | [`declarative_macros`] | covered: when to use them, how they work, matchers and transcribers, hygiene and scoping |
//! | *Procedural Macros* | [`procedural_macros`] | covered: types, compile-time cost, when to use each flavor, and the `TokenStream`/span/hygiene model |

pub mod declarative_macros;
pub mod procedural_macros;
