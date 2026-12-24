//! # Declarative Macros
//!
//! > Declarative macros are those defined using the `macro_rules!` syntax,
//! > which lets you conveniently define function-like macros without having to
//! > resort to writing a dedicated crate for the purpose (as you do with
//! > procedural macros). Once you’ve defined a declarative macro, you can
//! > invoke it using the name of the macro followed by an exclamation mark. I
//! > like to think of this kind of macro as a sort of compiler-assisted search
//! > and replace: it does the job for many regular, well-structured
//! > transformation tasks, and for eliminating repetitive boilerplate. ...
//! > Note, however, that not all function-like macros are declarative macros;
//! > `macro_rules!` itself is one example of this, and `format_args!` is
//! > another. The `!` suffix merely indicates to the compiler that the macro
//! > invocation will be replaced with different source code at compile time.
//!
//! > Since Rust’s parser specifically recognizes and parses macro invocations
//! > annotated with `!`, you can use them only in places where the parser
//! > allows them. They work in most places you’d expect, like in expression
//! > position or in an `impl` block, but not everywhere. For example, you
//! > cannot (at the time of writing) invoke a function-like macro where an
//! > identifier or match arm is expected.
//!
//! This section's modules:
//!
//! | Module | Book subsection | What it pins down |
//! | --- | --- | --- |
//! | [`when_to_use_them`] | *When to Use Them* | Listings 7-1 to 7-3: a `test_battery!` macro generating test modules, implementing a trait for a list of types, and why generics win when the code depends on the type |
//! | [`how_they_work`] | *How They Work* | tokens vs token trees, deferred parsing of macro input, and the five kinds of valid Rust a declarative macro may expand to |
//! | [`matchers_and_transcribers`] | *How to Write Declarative Macros* (Matchers, Transcribers) | Listing 7-4's two-part rule, first-to-last matching, fragment types, `$()` repetition in matchers and transcribers |
//! | [`hygiene`] | *How to Write Declarative Macros* (Hygiene, scoping) | Listings 7-5 and 7-6, the shared type/module/function namespace, fully qualified paths and `$crate`, textual scoping and `#[macro_export]` |

pub mod how_they_work;
pub mod hygiene;
pub mod matchers_and_transcribers;
pub mod when_to_use_them;
