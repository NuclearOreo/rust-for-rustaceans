//! # How Do They Work?
//!
//! > At the heart of all procedural macros is the `TokenStream` type, which
//! > can be iterated over to get the individual `TokenTree` items that make up
//! > that token stream. A `TokenTree` is either a single token—like an
//! > identifier, punctuation, or a literal—or another `TokenStream` enclosed in
//! > a delimiter like `()` or `{}`. By walking a `TokenStream`, you can parse
//! > out whatever syntax you wish as long as the individual tokens are valid
//! > Rust tokens. If you want to parse your input specifically as Rust code,
//! > you will likely want to use the `syn` crate ...
//!
//! > With most procedural macros, you want to not only parse a `TokenStream`
//! > but also produce Rust code to be injected into the program that invokes
//! > the procedural macro. There are two main ways to do so. The first is to
//! > manually construct a `TokenStream` and extend it one `TokenTree` at a
//! > time. The second is to use `TokenStream`’s implementation of `FromStr`,
//! > which lets you parse a string that contains Rust code into a `TokenStream`
//! > with `"".parse::<TokenStream>()`. You can also mix and match these; if you
//! > want to prepend some code to your macro’s input, just construct a
//! > `TokenStream` for the prologue, and then use the `Extend` trait to append
//! > the original input.
//!
//! > `TokenStream` also implements `Display`, which pretty-prints the tokens in
//! > the stream. This comes in super handy for debugging!
//!
//! > Tokens are very slightly more magical than I’ve described so far in that
//! > every token, and indeed every `TokenTree`, also has a _span_. Spans are
//! > how the compiler ties generated code back to the source code that
//! > generated it. Every token’s span marks where that token originated.
//!
//! > Spans are quite flexible, and they enable you to write procedural macros
//! > that can produce sophisticated error messages if you use the
//! > `compile_error!` macro. ... By setting the span of the `TokenTree` you
//! > generate for the `compile_error!` invocation to be equal to the span of
//! > some subset of the input, you are effectively telling the compiler to emit
//! > this compiler error and point the user to this part of the source.
//!
//! > The power of spans doesn’t end there; spans are also how Rust’s macro
//! > hygiene is implemented. When you construct an `Ident` token, you also give
//! > the span for that identifier, and that span dictates the scope of that
//! > identifier. If you set the identifier’s span to be `Span::call_site()`,
//! > the identifier is resolved where the macro was called from ... If, on the
//! > other hand, you set it to `Span::mixed_site()` then (variable) identifiers
//! > are resolved at the macro definition site ...

use super::token_model::{Delimiter, Resolution, Span, TokenStream, TokenTree};

fn tokens(text: &str) -> TokenStream {
    text.parse()
        .expect("model snippets are valid token streams")
}

macro_rules! name_as_debug {
    ($t:ty) => {
        impl ::core::fmt::Debug for $t {
            fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                ::core::write!(f, ::core::stringify!($t))
            }
        }
    };
}

/// A type whose `Debug` implementation comes from Listing 7-7's macro.
pub struct Meters(pub u32);

name_as_debug!(Meters);

/// Builds the `compile_error!` directive tokens for `message`, attaching
/// `span` to every generated token.
pub fn compile_error_tokens(message: &str, span: Span) -> TokenStream {
    let escaped = message.replace('\\', "\\\\").replace('"', "\\\"");
    let literal = TokenTree::literal(format!("\"{escaped}\""), span);
    let inner = TokenStream::from_trees(vec![literal]);
    TokenStream::from_trees(vec![
        TokenTree::ident("compile_error", span),
        TokenTree::punct('!', span),
        TokenTree::group(Delimiter::Parenthesis, inner, span),
    ])
}

/// A `syn`-style error: a message plus the span of the offending input.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SynError {
    /// The diagnostic message.
    pub message: String,
    /// The input span the diagnostic should point at.
    pub span: Span,
}

impl SynError {
    /// Turns this error into a `compile_error!` directive whose tokens all
    /// carry this error's span.
    pub fn to_compile_error(&self) -> TokenStream {
        compile_error_tokens(&self.message, self.span)
    }
}

/// A collection of independent errors, modeled after `syn::Error` holding
/// several errors so each can become its own `compile_error!` directive.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SynErrorSet {
    /// The collected errors, in insertion order.
    pub errors: Vec<SynError>,
}

impl SynErrorSet {
    /// An empty error set.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds an error with its own span.
    pub fn push(&mut self, message: impl Into<String>, span: Span) {
        self.errors.push(SynError {
            message: message.into(),
            span,
        });
    }

    /// One `compile_error!` token stream per collected error, each carrying
    /// its own span.
    pub fn to_compile_errors(&self) -> Vec<TokenStream> {
        self.errors.iter().map(SynError::to_compile_error).collect()
    }
}

fn all_tokens_have_span(stream: &TokenStream, span: Span) -> bool {
    stream.iter().all(|tree| {
        if tree.span() != span {
            return false;
        }
        if let TokenTree::Group { stream: inner, .. } = tree {
            all_tokens_have_span(inner, span)
        } else {
            true
        }
    })
}

/// Walking a `TokenStream` yields `TokenTree`s; a parenthesized group is one
/// `TokenTree` containing a nested stream of five token trees here.
pub fn token_stream_is_an_iterable_sequence_of_token_trees() {
    let stream = tokens("x - (a.b + 4)");
    assert_eq!(stream.len(), 3);

    let mut iter = stream.iter();
    assert!(matches!(
        iter.next(),
        Some(TokenTree::Ident(name, _)) if name == "x"
    ));
    assert!(matches!(iter.next(), Some(TokenTree::Punct('-', _))));
    match iter.next() {
        Some(TokenTree::Group {
            delimiter: Delimiter::Parenthesis,
            stream: inner,
            ..
        }) => assert_eq!(inner.len(), 5),
        other => panic!("expected a parenthesized group, got {other:?}"),
    }
    assert!(iter.next().is_none());
}

/// Tokens can be built by hand, parsed from a string, or mixed: build a
/// prologue and `Extend` it with the original input.
pub fn tokens_can_be_built_by_hand_parsed_and_extended() {
    let built = TokenStream::from_trees(vec![
        TokenTree::ident("fn", Span::call_site()),
        TokenTree::ident("generated", Span::call_site()),
        TokenTree::group(
            Delimiter::Parenthesis,
            TokenStream::new(),
            Span::call_site(),
        ),
        TokenTree::group(Delimiter::Brace, TokenStream::new(), Span::call_site()),
    ]);
    assert_eq!(built.to_string(), "fn generated () {}");

    let parsed: TokenStream = "fn parsed ( ) { }".parse().unwrap();
    assert_eq!(parsed.len(), 4);

    let input = tokens("fn body ( ) { }");
    let mut prefixed = tokens("const PROLOGUE : u32 = 1 ;");
    let prologue_len = prefixed.len();
    prefixed.extend(input.clone());
    assert_eq!(prefixed.len(), prologue_len + input.len());
    assert_eq!(
        prefixed.to_string(),
        "const PROLOGUE : u32 = 1 ; fn body () {}"
    );
}

/// `Display` pretty-prints the tokens, and the printed form parses back to the
/// same stream.
pub fn token_stream_display_pretty_prints_and_round_trips() {
    let original: TokenStream = "x + (a * b)".parse().unwrap();
    let displayed = original.to_string();
    assert_eq!(displayed, "x + (a * b)");
    let reparsed: TokenStream = displayed.parse().unwrap();
    assert_eq!(reparsed, original);
}

/// Listing 7-7: `name_as_debug!` generates a `Debug` implementation that
/// prints the provided type's name.
///
/// The book's invalid invocation `name_as_debug!(u31)` is rejected because the
/// `$t` in `impl Debug for $t` carries the invocation argument's span:
///
/// ```compile_fail,E0425
/// macro_rules! name_as_debug {
///     ($t:ty) => {
///         impl ::core::fmt::Debug for $t {
///             fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
///                 ::core::write!(f, ::core::stringify!($t))
///             }
///         }
///     };
/// }
///
/// name_as_debug!(u31);
/// ```
///
/// The compiler points the error at the `u31` argument:
///
/// ```text
/// error[E0425]: cannot find type `u31` in this scope
///  --> src/lib.rs:...
///   |
///   | name_as_debug!(u31);
///   |                ^^^ not found in this scope
/// ```
pub fn listing_7_7_name_as_debug_generates_debug_impl() {
    assert_eq!(format!("{:?}", Meters(1)), "Meters");
}

/// A generated `compile_error!` directive inherits the span of the offending
/// input token, so the diagnostic points at the caller's subset of tokens.
pub fn compile_error_directive_carries_the_input_span() {
    let bad_input: TokenStream = "u31".parse().unwrap();
    let input_span = bad_input.as_slice()[0].span();
    let error = SynError {
        message: "cannot find type `u31` in this scope".to_string(),
        span: input_span,
    };
    let directive = error.to_compile_error();
    assert!(all_tokens_have_span(&directive, Span::call_site()));
    assert_eq!(
        directive.to_string(),
        "compile_error ! (\"cannot find type `u31` in this scope\")"
    );
}

/// A `syn`-style error collection becomes one `compile_error!` per error, each
/// keeping its own span.
pub fn syn_error_set_emits_one_directive_per_error_with_own_span() {
    let mut errors = SynErrorSet::new();
    errors.push("first error", Span::call_site());
    errors.push("second error", Span::mixed_site());

    let directives = errors.to_compile_errors();
    assert_eq!(directives.len(), 2);
    assert!(all_tokens_have_span(&directives[0], Span::call_site()));
    assert!(all_tokens_have_span(&directives[1], Span::mixed_site()));
    assert!(directives[0].to_string().contains("first error"));
    assert!(directives[1].to_string().contains("second error"));
}

/// Spans choose which universe an `Ident` resolves in: `call_site` sees the
/// caller's variables, while `mixed_site` sees the macro definition's
/// variables.
pub fn spans_choose_call_site_or_mixed_site_hygiene() {
    let call_scope = ["caller_tmp"];
    let definition_scope = ["macro_tmp"];

    assert_eq!(
        Span::call_site().resolve_variable("caller_tmp", &call_scope, &definition_scope),
        Resolution::CallSite
    );
    assert_eq!(
        Span::call_site().resolve_variable("macro_tmp", &call_scope, &definition_scope),
        Resolution::Unresolved
    );
    assert_eq!(
        Span::mixed_site().resolve_variable("macro_tmp", &call_scope, &definition_scope),
        Resolution::DefinitionSite
    );
    assert_eq!(
        Span::mixed_site().resolve_variable("caller_tmp", &call_scope, &definition_scope),
        Resolution::Unresolved
    );

    assert_eq!(
        Span::call_site().resolve_variable("shared", &["shared"], &["shared"]),
        Resolution::CallSite
    );
    assert_eq!(
        Span::mixed_site().resolve_variable("shared", &["shared"], &["shared"]),
        Resolution::DefinitionSite
    );

    assert_eq!(
        TokenTree::ident("tmp", Span::mixed_site()).span(),
        Span::mixed_site()
    );
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn token_stream_is_an_iterable_sequence_of_token_trees_runs() {
        token_stream_is_an_iterable_sequence_of_token_trees();
    }

    #[test]
    fn tokens_can_be_built_by_hand_parsed_and_extended_runs() {
        tokens_can_be_built_by_hand_parsed_and_extended();
    }

    #[test]
    fn token_stream_display_pretty_prints_and_round_trips_runs() {
        token_stream_display_pretty_prints_and_round_trips();
    }

    #[test]
    fn listing_7_7_name_as_debug_generates_debug_impl_runs() {
        listing_7_7_name_as_debug_generates_debug_impl();
    }

    #[test]
    fn compile_error_directive_carries_the_input_span_runs() {
        compile_error_directive_carries_the_input_span();
    }

    #[test]
    fn syn_error_set_emits_one_directive_per_error_with_own_span_runs() {
        syn_error_set_emits_one_directive_per_error_with_own_span();
    }

    #[test]
    fn spans_choose_call_site_or_mixed_site_hygiene_runs() {
        spans_choose_call_site_or_mixed_site_hygiene();
    }
}
