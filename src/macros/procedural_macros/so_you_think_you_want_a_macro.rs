//! # So You Think You Want a Macro
//!
//! > Derive macros are used for one thing, and one thing only: to automate the
//! > implementation of a trait where automation is possible. ... In practice,
//! > you should consider adding a derive macro for a trait only if the trait is
//! > implemented often and if its implementation for any given type is fairly
//! > obvious. ...
//!
//! > In general, you want the derivation of a trait to match the developer’s
//! > intuition for what it probably does. If there is no obvious derivation for
//! > a trait, or worse yet, if your derivation does not match the obvious
//! > implementation, then you’re probably better off not giving it a derive
//! > macro.
//!
//! > There are two particularly good reasons to reach for a function-like
//! > macro:
//! >
//! > - If you already have a declarative macro, and its definition is becoming
//! >   so hairy that the macro is hard to maintain.
//! > - If you have a pure function that you need to be able to execute at
//! >   compile time but cannot express it with `const fn`. ... anything that
//! >   does not merely transform the input at compile time but actually
//! >   computes over it is likely to be a good candidate.
//! >
//! > I do not recommend reaching for a function-like macro just so that you can
//! > break hygiene within your macro.
//!
//! > Over the years and time and time again, I have seen four ways in which
//! > attribute macros add tremendous value:
//! >
//! > - Test generation
//! > - Framework annotations
//! > - Transparent middleware
//! > - Type transformers

use super::token_model::{Delimiter, Span, TokenStream, TokenTree, ident_after};

fn tokens(text: &str) -> TokenStream {
    text.parse()
        .expect("model snippets are valid token streams")
}

/// The book's two conditions for a derive macro: the trait is implemented
/// often and the derivation is obvious. The threshold is an illustrative
/// model, not a rule from the book.
pub fn is_good_derive_candidate(implementations: usize, obvious: bool) -> bool {
    obvious && implementations >= 3
}

/// The two good reasons to reach for a function-like procedural macro, plus
/// the non-reason the book warns against.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FunctionLikeReason {
    /// An existing declarative macro has become too hairy to maintain.
    HairyDeclarative,
    /// A pure computation must run at compile time and cannot be a `const fn`.
    CompileTimeComputation,
    /// Just wanting to break hygiene — the book recommends against this.
    BreakHygiene,
}

/// Whether `reason` is one of the book's two recommended uses of a
/// function-like procedural macro. Breaking hygiene is not a good reason.
pub fn is_good_function_like_reason(reason: FunctionLikeReason) -> bool {
    matches!(
        reason,
        FunctionLikeReason::HairyDeclarative | FunctionLikeReason::CompileTimeComputation
    )
}

/// Decodes a string of hexadecimal pairs into bytes, the pure computation a
/// `hex-literal`-style macro performs at expansion time.
///
/// # Errors
///
/// Returns an error when the input has an odd number of digits, is not ASCII
/// hex, or contains an invalid pair.
pub fn decode_hex(input: &str) -> Result<Vec<u8>, String> {
    if !input.len().is_multiple_of(2) {
        return Err("hex input must have an even number of digits".to_string());
    }
    let (pairs, _remainder) = input.as_bytes().as_chunks::<2>();
    pairs
        .iter()
        .map(|pair| {
            let pair = std::str::from_utf8(&pair[..])
                .map_err(|_| "hex input must be ASCII".to_string())?;
            u8::from_str_radix(pair, 16).map_err(|_| format!("invalid hex pair `{pair}`"))
        })
        .collect()
}

/// Function-like procedural macro model: parses one string literal, computes
/// its bytes with [`decode_hex`], and emits those bytes as tokens.
///
/// # Errors
///
/// Returns an error if the input is not one quoted string literal or if the
/// hex string is invalid.
pub fn function_like_hex_literal(input: TokenStream) -> Result<TokenStream, String> {
    let [TokenTree::Literal(text, _)] = input.as_slice() else {
        return Err("expected one string literal".to_string());
    };
    let digits = text
        .strip_prefix('"')
        .and_then(|rest| rest.strip_suffix('"'))
        .ok_or_else(|| "expected a string literal".to_string())?;
    let bytes = decode_hex(digits)?;
    let rendered = bytes
        .iter()
        .map(|byte| format!("{byte}u8"))
        .collect::<Vec<_>>()
        .join(", ");
    format!("[ {rendered} ]").parse()
}

fn generated_test(case: &str, body: &TokenStream) -> TokenStream {
    let span = Span::call_site();
    let mut body_tokens = tokens(&format!("let case_value = {case} ;"));
    body_tokens.extend(body.clone());

    let mut test = TokenStream::new();
    test.push(TokenTree::punct('#', span));
    test.push(TokenTree::group(Delimiter::Bracket, tokens("test"), span));
    test.push(TokenTree::ident("fn", span));
    test.push(TokenTree::ident(format!("case_{case}"), span));
    test.push(TokenTree::group(
        Delimiter::Parenthesis,
        TokenStream::new(),
        span,
    ));
    test.push(TokenTree::group(Delimiter::Brace, body_tokens, span));
    test
}

/// Attribute model for test generation: a repeatable `#[test_case(...)]`
/// annotation repeats the item once per case, binding each case's value.
pub fn test_generation_attribute(cases: &[&str], body: TokenStream) -> TokenStream {
    let mut expanded = TokenStream::new();
    for case in cases {
        expanded.extend(generated_test(case, &body));
    }
    expanded
}

/// A route extracted from a framework-annotation attribute.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Route {
    /// The path literal from the attribute, e.g. `"/<name>"`.
    pub path: String,
    /// The annotated function's name.
    pub handler: String,
}

/// Attribute model for a framework annotation such as `#[get("/<name>")]`:
/// the attribute carries a mini-DSL value and the item supplies the handler.
///
/// # Errors
///
/// Returns an error if the attribute is not one string literal or the item is
/// not a function.
pub fn framework_annotation(attribute: TokenStream, item: TokenStream) -> Result<Route, String> {
    let [TokenTree::Literal(literal, _)] = attribute.as_slice() else {
        return Err("expected a route path string literal".to_string());
    };
    let path = literal
        .strip_prefix('"')
        .and_then(|rest| rest.strip_suffix('"'))
        .ok_or_else(|| "expected a string literal path".to_string())?;
    let handler = ident_after(&item, "fn").ok_or_else(|| "expected a function item".to_string())?;
    Ok(Route {
        path: path.to_string(),
        handler,
    })
}

/// Attribute model for transparent middleware: injects a prelude and an
/// epilogue inside the function body while preserving the original code.
pub fn instrument_function(item: TokenStream) -> TokenStream {
    let mut out = TokenStream::new();
    let mut instrumented = false;
    for tree in item {
        match tree {
            TokenTree::Group {
                delimiter: Delimiter::Brace,
                stream,
                span,
            } if !instrumented => {
                let mut body = tokens("log_enter ( ) ;");
                body.extend(stream);
                body.extend(tokens("log_exit ( ) ;"));
                out.push(TokenTree::group(Delimiter::Brace, body, span));
                instrumented = true;
            }
            other => out.push(other),
        }
    }
    out
}

/// The pieces a type-transformer attribute produces: the changed definition,
/// plus helper types, methods, and static safety checks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransformedType {
    /// The annotated type's changed definition.
    pub definition: TokenStream,
    /// Helper types generated by the attribute.
    pub helper_items: Vec<TokenStream>,
    /// Methods added to the annotated type.
    pub methods: Vec<TokenStream>,
    /// Static safety checks generated by the attribute.
    pub safety_checks: Vec<TokenStream>,
}

/// Attribute model for a type transformer: changes the annotated struct's
/// definition and emits helper types, methods, and static safety checks, the
/// things the book says `pin_project` does.
///
/// # Errors
///
/// Returns an error if the item is not a brace-delimited `struct`.
pub fn type_transformer(item: TokenStream) -> Result<TransformedType, String> {
    let name = ident_after(&item, "struct").ok_or_else(|| "expected a struct item".to_string())?;

    let mut transformation = TokenStream::new();
    let mut modified = false;
    for tree in item {
        match tree {
            TokenTree::Group {
                delimiter: Delimiter::Brace,
                mut stream,
                span,
            } if !modified => {
                stream.extend(tokens(", __pin_marker : ( )"));
                transformation.push(TokenTree::group(Delimiter::Brace, stream, span));
                modified = true;
            }
            other => transformation.push(other),
        }
    }
    if !modified {
        return Err("expected a struct with brace-delimited fields".to_string());
    }

    let helper_items = vec![tokens(&format!(
        "struct __{name}Projection {{ __projected : bool }}"
    ))];
    let methods = vec![tokens(&format!(
        "impl {name} {{ fn project ( & self ) -> __{name}Projection {{ __{name}Projection {{ __projected : true }} }} }}"
    ))];
    let safety_checks = vec![tokens(&format!(
        "const _ : ( ) = assert ! ( :: core :: mem :: size_of :: < {name} > ( ) > 0 ) ;"
    ))];

    Ok(TransformedType {
        definition: transformation,
        helper_items,
        methods,
        safety_checks,
    })
}

/// Derive macros are for traits that are implemented often and whose
/// derivation is obvious; a frequent but non-obvious implementation is the
/// wrong fit.
pub fn derive_candidate_requires_obvious_and_frequent_impls() {
    assert!(is_good_derive_candidate(12, true));
    assert!(!is_good_derive_candidate(12, false));
    assert!(!is_good_derive_candidate(1, true));
}

/// The two good reasons for a function-like macro are a hairy declarative
/// macro and compile-time computation; breaking hygiene is not one.
pub fn function_like_candidate_reasons() {
    assert!(is_good_function_like_reason(
        FunctionLikeReason::HairyDeclarative
    ));
    assert!(is_good_function_like_reason(
        FunctionLikeReason::CompileTimeComputation
    ));
    assert!(!is_good_function_like_reason(
        FunctionLikeReason::BreakHygiene
    ));
}

/// A `hex-literal`-style function-like macro computes over the input tokens
/// rather than just rearranging them.
pub fn function_like_computes_hex_bytes_at_expansion_time() {
    let output = function_like_hex_literal(tokens("\"4a4b\"")).expect("valid hex");
    let rendered = output.to_string();
    assert!(rendered.contains("74u8"));
    assert!(rendered.contains("75u8"));
    assert_eq!(decode_hex("4a4b").unwrap(), vec![0x4a, 0x4b]);
    assert!(function_like_hex_literal(tokens("42")).is_err());
}

/// A repeatable test attribute marks one item to be repeated once per input.
pub fn attribute_test_generation_repeats_item_per_case() {
    let body = tokens("record ( case_value ) ;");
    let expanded = test_generation_attribute(&["1", "2"], body);
    let rendered = expanded.to_string();
    assert_eq!(rendered.matches("# [test]").count(), 2);
    assert!(rendered.contains("fn case_1"));
    assert!(rendered.contains("let case_value = 1"));
    assert!(rendered.contains("fn case_2"));
    assert!(rendered.contains("let case_value = 2"));
}

/// A framework annotation turns `#[get("/<name>")] fn hello(...)` into a
/// route record without a separate configuration boilerplate.
pub fn attribute_framework_annotation_extracts_route_dsl() {
    let route = framework_annotation(
        tokens("\"/<name>\""),
        tokens("fn hello ( name : String ) { }"),
    )
    .expect("valid route annotation");
    assert_eq!(
        route,
        Route {
            path: "/<name>".to_string(),
            handler: "hello".to_string(),
        }
    );
}

/// Transparent middleware injects instrumentation into the function body
/// without changing the function's own code.
pub fn attribute_transparent_middleware_wraps_function_body() {
    let output = instrument_function(tokens("fn work ( ) -> u32 { return 42 ; }"));
    assert_eq!(
        output.to_string(),
        "fn work () - > u32 {log_enter () ; return 42 ; log_exit () ;}"
    );
}

/// A type transformer changes the annotated type and emits helper types,
/// methods, and static sanity checks.
pub fn attribute_type_transformer_changes_definition_and_adds_items() {
    let transformed =
        type_transformer(tokens("struct Meters { value : u32 }")).expect("valid struct");
    assert!(transformed.definition.to_string().contains("__pin_marker"));
    assert_eq!(transformed.helper_items.len(), 1);
    assert!(
        transformed.helper_items[0]
            .to_string()
            .contains("__MetersProjection")
    );
    assert_eq!(transformed.methods.len(), 1);
    assert!(transformed.methods[0].to_string().contains("fn project"));
    assert_eq!(transformed.safety_checks.len(), 1);
    assert!(transformed.safety_checks[0].to_string().contains("assert"));
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn derive_candidate_requires_obvious_and_frequent_impls_runs() {
        derive_candidate_requires_obvious_and_frequent_impls();
    }

    #[test]
    fn function_like_candidate_reasons_runs() {
        function_like_candidate_reasons();
    }

    #[test]
    fn function_like_computes_hex_bytes_at_expansion_time_runs() {
        function_like_computes_hex_bytes_at_expansion_time();
    }

    #[test]
    fn attribute_test_generation_repeats_item_per_case_runs() {
        attribute_test_generation_repeats_item_per_case();
    }

    #[test]
    fn attribute_framework_annotation_extracts_route_dsl_runs() {
        attribute_framework_annotation_extracts_route_dsl();
    }

    #[test]
    fn attribute_transparent_middleware_wraps_function_body_runs() {
        attribute_transparent_middleware_wraps_function_body();
    }

    #[test]
    fn attribute_type_transformer_changes_definition_and_adds_items_runs() {
        attribute_type_transformer_changes_definition_and_adds_items();
    }
}
