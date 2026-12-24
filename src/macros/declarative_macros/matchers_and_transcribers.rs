//! # How to Write Declarative Macros: Matchers and Transcribers
//!
//! > Declarative macros consist of two main parts: _matchers_ and
//! > _transcribers_. A given macro can have many matchers, and each matcher has
//! > an associated transcriber. When the compiler finds a macro invocation, it
//! > walks the macro’s matchers from first to last, and when it finds a matcher
//! > that matches the tokens in the invocation, it substitutes the invocation
//! > by walking the tokens of the corresponding transcriber.
//!
//! Listing 7-4 shows the two parts:
//!
//! ```text
//! macro_rules! /* macro name */ {
//!     (/* 1st matcher */) => { /* 1st transcriber */ };
//!     (/* 2nd matcher */) => { /* 2nd transcriber */ };
//! }
//! ```
//!
//! > You can think of a macro matcher as a token tree that the compiler tries
//! > to twist and bend in predefined ways to match the input token tree it was
//! > given at the invocation site. As an example, consider a macro with the
//! > matcher `$a:ident + $b:expr`. ... If the macro is invoked with
//! > `x + 3 * 5`, the compiler notices that the matcher matches if it sets
//! > `$a = x` and `$b = 3 * 5`. Even though `*` never appears in the matcher,
//! > the compiler realizes that `3 * 5` is a valid expression ...
//!
//! > Matchers can get pretty hairy, but they have huge expressive power, much
//! > like regular expressions. For a not-too-hairy example, this matcher
//! > accepts a sequence (`$()`) of one or more (`+`) comma-separated (`),`)
//! > key/value pairs given in `key => value` format: `$($key:expr => $value:expr),+`
//!
//! > Once the compiler has matched a declarative macro matcher, it generates
//! > code using the matcher’s associated transcriber. ... If you have
//! > repetition in the matcher (like `$(),+` in that same example), you can
//! > use the same syntax in the transcriber and it will be repeated once for
//! > each match in the input ... For example ... `$(map.insert($key, $value);)+`
//! > Notice that here we want a semicolon for each repetition, not just to
//! > delimit the repetition, so we place the semicolon inside the repetition
//! > parentheses.

// Listing 7-4's shape: arms are tried first to last and the first full match
// wins. The first macro puts the specific matcher first; the second puts the
// catch-all `:expr` first and shadows its literal arm.
macro_rules! first_match {
    (0) => {
        "literal zero"
    };
    ($e:expr) => {
        "expression"
    };
}

macro_rules! reversed_match {
    ($e:expr) => {
        "expression"
    };
    (0) => {
        "literal zero"
    };
}

// `$b:expr` matches the whole `3 * 5` even though `*` is absent from the
// matcher.
macro_rules! ident_plus_expr {
    ($a:ident + $b:expr) => {
        $a + $b
    };
}

// The fragment types the book mentions, plus a couple of neighbours.
macro_rules! ident_text {
    ($i:ident) => {
        stringify!($i)
    };
}

macro_rules! expr_value {
    ($e:expr) => {
        $e
    };
}

macro_rules! type_size {
    ($t:ty) => {
        ::core::mem::size_of::<$t>()
    };
}

macro_rules! single_token_tree {
    ($t:tt) => {
        stringify!($t)
    };
}

macro_rules! literal_value {
    ($l:literal) => {
        $l
    };
}

macro_rules! matches_pattern {
    ($p:pat) => {
        match 2 {
            $p => true,
            _ => false,
        }
    };
}

// The book's `$($key:expr => $value:expr),+` matcher and
// `$(map.insert($key, $value);)+` transcriber, with an optional trailing comma
// (`$(,)?`) on the invocation side.
macro_rules! insert_all_into {
    ($map:expr; $($key:expr => $value:expr),+ $(,)?) => {
        $( $map.insert($key, $value); )+
    };
}

// Nested repetitions: each metavariable is used at the same repetition depth
// it was matched at.
macro_rules! make_matrix {
    ($( [$($x:expr),*] ),*) => {
        vec![ $( vec![ $($x),* ] ),* ]
    };
}

/// Listing 7-4: the compiler walks arms from first to last, so the literal arm
/// matches `0` only when it appears before the `:expr` arm.
pub fn listing_7_4_matchers_are_tried_from_first_to_last() {
    assert_eq!(first_match!(0), "literal zero");
    assert_eq!(first_match!(1 + 1), "expression");
    assert_eq!(reversed_match!(0), "expression");
}

/// In `$a:ident + $b:expr`, `$b` absorbs the entire expression `3 * 5` even
/// though `*` never appears in the matcher.
pub fn ident_and_expr_matchers_partition_tokens() {
    let x = 1;
    assert_eq!(ident_plus_expr!(x + 3 * 5), 16);
}

/// `:ident`, `:expr`, `:ty`, `:tt`, `:literal`, and `:pat` each accept a
/// different kind of grammar fragment. The full list lives in the Reference's
/// *Macros by Example* chapter.
pub fn fragment_types_accept_the_named_grammar() {
    assert_eq!(ident_text!(value), "value");
    let expr = expr_value!(2 + 3 * 4);
    assert_eq!(expr, 14);
    assert_eq!(type_size!(u32), 4);
    assert_eq!(type_size!(u8), 1);
    assert_eq!(single_token_tree!(hello), "hello");
    let number = literal_value!(42);
    assert_eq!(number, 42);
    let greeting = literal_value!("hi");
    assert_eq!(greeting, "hi");
    assert!(matches_pattern!(1 | 2));
    assert!(!matches_pattern!(3));
}

/// The `$($key:expr => $value:expr),+` matcher accepts arbitrarily complex
/// expressions for keys and values, and the transcriber repeats per pair.
pub fn key_value_repetition_builds_insert_calls() {
    use std::collections::BTreeMap;

    let mut map: BTreeMap<i32, i32> = BTreeMap::new();
    insert_all_into!(map; 1 + 1 => 4, 2 * 2 => 8,);
    assert_eq!(map.get(&2), Some(&4));
    assert_eq!(map.get(&4), Some(&8));
    assert_eq!(map.len(), 2);
}

/// Nested `$()` repetitions repeat at their matching depth.
pub fn nested_repetitions_build_a_matrix() {
    assert_eq!(make_matrix!([1, 2], [3, 4]), vec![vec![1, 2], vec![3, 4]]);
}

/// The book's note that a transcriber repetition must contain a metavariable
/// from that repetition is a compile-time rejection with no `E` code, so it is
/// recorded as text:
///
/// ```text
/// error: attempted to repeat an expression containing no syntax variables
///        matched as repeating at this depth
///  --> src/lib.rs:...
///   |
///   | macro_rules! kv { ($($k:expr => $v:expr),+) => { $(println!("hi");)+ }; }
///   |                                                   ^^^^^^^^^^^^^^^^^
/// ```
///
/// Using a metavariable at the wrong depth is also rejected without an `E`
/// code (`error: variable `b` is still repeating at this depth`).
pub fn repetition_requires_a_metavariable_at_that_depth() {}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn listing_7_4_matchers_are_tried_from_first_to_last_runs() {
        listing_7_4_matchers_are_tried_from_first_to_last();
    }

    #[test]
    fn ident_and_expr_matchers_partition_tokens_runs() {
        ident_and_expr_matchers_partition_tokens();
    }

    #[test]
    fn fragment_types_accept_the_named_grammar_runs() {
        fragment_types_accept_the_named_grammar();
    }

    #[test]
    fn key_value_repetition_builds_insert_calls_runs() {
        key_value_repetition_builds_insert_calls();
    }

    #[test]
    fn nested_repetitions_build_a_matrix_runs() {
        nested_repetitions_build_a_matrix();
    }

    #[test]
    fn repetition_requires_a_metavariable_at_that_depth_runs() {
        repetition_requires_a_metavariable_at_that_depth();
    }
}
