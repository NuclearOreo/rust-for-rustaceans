//! # How They Work
//!
//! > Tokens are the lowest-level building blocks of a language, such as
//! > numbers, punctuation characters, string and character literals, and
//! > identifiers; at this level, there’s no distinction between language
//! > keywords and variable names. For example, the text `(value + 4)` would be
//! > represented by the five-token sequence `(`, `value`, `+`, `4`, `)` in
//! > Rust-like grammar.
//!
//! > Technically, the compiler does do a little bit of parsing for the input
//! > to a macro. Specifically, it parses out basic things like string literals
//! > and delimited groups and so produces a sequence of token _trees_ rather
//! > than just tokens. For example, the code `x - (a.b + 4)` parses as a
//! > sequence of three token trees. The first token tree is a single token that
//! > is the identifier `x`, the second is a single token that is the
//! > punctuation character `-`, and the third is a group (using parentheses as
//! > the delimiter) ...
//!
//! > This means that the input to a macro does not necessarily have to be
//! > valid Rust, but it must consist of code that the Rust compiler can parse.
//! > For example, you couldn’t write `for <- x` in Rust outside of a macro
//! > invocation, but inside of a macro invocation you can, as long as the
//! > macro produces valid syntax. On the other hand, you cannot pass `for {`
//! > to a macro because it doesn’t have a closing brace.
//!
//! > Declarative macros always generate valid Rust as output. ... A
//! > declarative macro must generate an expression (basically anything that
//! > you can assign to a variable), a statement such as `let x = 1;`, an item
//! > like a trait definition or `impl` block, a type, or a `match` pattern.

// A single `:tt` matches one token tree, so a parenthesized group is one
// token tree even though it contains several tokens inside.
macro_rules! is_three_token_trees {
    ($a:tt $b:tt $c:tt) => {
        true
    };
    ($($rest:tt)*) => {
        false
    };
}

// Input tokens need only be token trees the macro can parse; `for <-` is not
// valid Rust outside a macro invocation, but the matcher consumes it and the
// transcriber emits a valid expression.
macro_rules! accept_non_rust_input {
    (for <- $x:expr) => {
        $x + 1
    };
}

// One macro per output category the book lists.
macro_rules! twice {
    ($e:expr) => {
        $e * 2
    };
}

macro_rules! bind_local {
    ($name:ident, $value:expr) => {
        let $name = $value;
    };
}

macro_rules! define_answer {
    ($name:ident) => {
        fn $name() -> u32 {
            42
        }
    };
}

macro_rules! byte_type {
    () => {
        u8
    };
}

macro_rules! one_or_two {
    () => {
        1 | 2
    };
}

/// `x - (a.b + 4)` is three token trees: `x`, `-`, and the parenthesized
/// group. Without the parentheses it is five token trees, so the second
/// matcher arm wins.
// The macro expands to a literal `true`/`false`; the constant assertion is
// exactly the token-tree-count demo, so keep it rather than deleting the check.
#[allow(clippy::assertions_on_constants)]
pub fn listing_7_x_token_trees_are_the_unit_of_macro_matching() {
    assert!(is_three_token_trees!(x - (a.b + 4)));
    assert!(!is_three_token_trees!(x - a.b + 4));
}

/// `for <- 4` is not valid Rust, but the compiler defers parsing the macro
/// invocation's contents, so the matcher can consume the token trees and the
/// transcriber can produce a valid expression.
pub fn input_need_not_be_valid_rust() {
    assert_eq!(accept_non_rust_input!(for <- 4), 5);
}

/// A declarative macro's output must parse as valid Rust in one of the five
/// positions the book lists: expression, statement, item, type, or `match`
/// pattern.
// The explicit `match` keeps the pattern-position expansion in the arm, which
// is the point; `matches!` would hide it behind another macro.
#[allow(clippy::match_like_matches_macro)]
pub fn output_is_valid_rust_in_expression_statement_item_type_pattern_positions() {
    // Expression position.
    let eight = twice!(4);
    assert_eq!(eight, 8);

    // Statement position: the transcriber emits `let bound_by_macro = 41;`.
    bind_local!(bound_by_macro, 41);
    assert_eq!(bound_by_macro, 41);

    // Item position: a function definition inside this block.
    define_answer!(answer);
    assert_eq!(answer(), 42);

    // Type position.
    type Byte = byte_type!();
    let value: Byte = 255;
    assert_eq!(value, 255);

    // Pattern position.
    let matched = match 2 {
        one_or_two!() => true,
        _ => false,
    };
    assert!(matched);
}

/// The book's "cannot pass `for {`" and "cannot generate half a construct"
/// claims are rejection diagnostics with no `E` error code, so they are
/// recorded here as text rather than as doctests:
///
/// ```text
/// error: mismatched closing delimiter: `)`
///  --> src/lib.rs:...
///   |
///   | accept_any!(for {);
///   |                 -   ^^ mismatched closing delimiter
///   |                 |   unclosed delimiter
/// ```
///
/// A transcriber that leaves a delimiter unclosed fails to parse as a macro
/// definition in the first place:
///
/// ```text
/// error: this file contains an unclosed delimiter
///  --> src/lib.rs:...
///   |
///   | macro_rules! half_fn { ($n:ident) => { fn $n() { }; }
///   |                      - unclosed delimiter
/// ```
pub fn malformed_token_trees_and_unclosed_transcribers_have_no_error_code() {}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn listing_7_x_token_trees_are_the_unit_of_macro_matching_runs() {
        listing_7_x_token_trees_are_the_unit_of_macro_matching();
    }

    #[test]
    fn input_need_not_be_valid_rust_runs() {
        input_need_not_be_valid_rust();
    }

    #[test]
    fn output_is_valid_rust_in_expression_statement_item_type_pattern_positions_runs() {
        output_is_valid_rust_in_expression_statement_item_type_pattern_positions();
    }

    #[test]
    fn malformed_token_trees_and_unclosed_transcribers_have_no_error_code_runs() {
        malformed_token_trees_and_unclosed_transcribers_have_no_error_code();
    }
}
