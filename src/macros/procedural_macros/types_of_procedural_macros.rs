//! # Types of Procedural Macros
//!
//! > Procedural macros come in three different flavors, each specialized to a
//! > particular common use case:
//! >
//! > - Function-like macros, like the ones that `macro_rules!` generates
//! > - Attribute macros, like `#[test]`
//! > - Derive macros, like `#[derive(Serialize)]`
//! >
//! > All three types use the same underlying mechanism: the compiler provides
//! > your macro with a sequence of tokens, and it expects you to produce a
//! > sequence of tokens in return that are (probably) related to the input
//! > tree. However, they differ in how the macro is invoked and how its output
//! > is handled.
//!
//! > The function-like macro is the simplest form of procedural macro. Like a
//! > declarative macro, it simply replaces the macro code at the call site with
//! > the code that the procedural macro returns. However, unlike with
//! > declarative macros, all the guard rails are off: these macros (like all
//! > procedural macros) are not required to be hygienic and will not protect
//! > you from interacting with identifiers in the surrounding code at the call
//! > site. Instead, your macros are expected to explicitly call out which
//! > identifiers should overlap with the surrounding code (using
//! > `Span::call_site`) and which should be treated as private to the macro
//! > (using `Span::mixed_site`, which we’ll discuss later).
//!
//! > The attribute macro also replaces the item that the attribute is assigned
//! > to wholesale, but this one takes two inputs: the token tree that appears
//! > in the attribute (minus the attribute’s name) and the token tree of the
//! > entire item it is attached to, including any other attributes that item may
//! > have. Attribute macros allow you to easily write a procedural macro that
//! > transforms an item, such as by adding a prelude or epilogue to a function
//! > definition (like `#[test]` does) or by modifying the fields of a struct.
//!
//! > The derive macro is slightly different from the other two in that it adds
//! > to, rather than replaces, the target of the macro. ... you can append
//! > items only after the annotated item; you can’t replace the annotated item,
//! > and you cannot have the derivation take arguments. Derive macros do allow
//! > you to define _helper attributes_—attributes that can be placed inside the
//! > annotated type to give clues to the derive macro (like `#[serde(skip)]`
//! > )—but these function mostly like markers and are not independent macros.
//!
//! A real crate exports these through `#[proc_macro]`,
//! `#[proc_macro_attribute]`, and `#[proc_macro_derive(Name, attributes(helper))]`
//! in a manifest with:
//!
//! ```toml
//! [lib]
//! proc-macro = true
//! ```
//!
//! This dependency-free section models the input/output contract of each
//! flavor over [`token_model`](super::token_model).

use super::token_model::{Delimiter, Span, TokenStream, TokenTree, ident_after};

fn tokens(text: &str) -> TokenStream {
    text.parse()
        .expect("model snippets are valid token streams")
}

/// Function-like procedural macro model: replaces the call site with tokens.
///
/// It parses the input literal `21` and returns the computed literal `42`,
/// showing the parser + code-generation shape. It returns tokens with an
/// explicit span; procedural macros are not required to be hygienic.
///
/// # Errors
///
/// Returns an error if the input is not exactly one integer literal.
pub fn function_like_double(input: TokenStream) -> Result<TokenStream, String> {
    let [TokenTree::Literal(text, _)] = input.as_slice() else {
        return Err("expected a single integer literal".to_string());
    };
    let value: u32 = text
        .parse()
        .map_err(|_| format!("expected an integer literal, got `{text}`"))?;
    Ok(TokenStream::from_trees(vec![TokenTree::literal(
        (value * 2).to_string(),
        Span::call_site(),
    )]))
}

/// Attribute macro model: takes the attribute's tokens and the whole item,
/// including any other attributes, and replaces the item.
///
/// The model builds a prelude const from the attribute argument, keeps the
/// entire original item (including `#[inline]`), and appends an epilogue.
pub fn attribute_macro(attribute: TokenStream, item: TokenStream) -> TokenStream {
    let mut out: TokenStream = format!("const ATTRIBUTE_ARG : & str = {attribute} ;")
        .parse()
        .expect("attribute tokens form a const snippet");
    out.extend(item);
    out.extend(tokens("const EPILOGUE : & str = \"done\" ;"));
    out
}

/// Derive macro model: may append generated items after the annotated item,
/// cannot replace the item, and rejects attribute arguments.
///
/// # Errors
///
/// Returns an error if the derive received arguments or the item is not a
/// `struct`.
pub fn derive_model(
    attribute_args: &TokenStream,
    item: &TokenStream,
) -> Result<TokenStream, String> {
    if !attribute_args.is_empty() {
        return Err("derive macros cannot take arguments".to_string());
    }
    let name = ident_after(item, "struct").ok_or_else(|| "expected a struct item".to_string())?;
    let mut out = item.clone();
    out.extend(tokens(&format!(
        "impl {name} {{ pub fn derived ( & self ) -> u32 {{ 1 }} }}"
    )));
    Ok(out)
}

/// Whether a helper marker attribute such as `#[skip]` occurs in the item,
/// including inside delimited groups.
pub fn has_helper_attribute(stream: &TokenStream, helper: &str) -> bool {
    let trees = stream.as_slice();
    trees
        .iter()
        .enumerate()
        .any(|(index, tree)| match (tree, trees.get(index + 1)) {
            (
                TokenTree::Punct('#', _),
                Some(TokenTree::Group {
                    delimiter: Delimiter::Bracket,
                    stream: inner,
                    ..
                }),
            ) => matches!(
                inner.as_slice().first(),
                Some(TokenTree::Ident(name, _)) if name == helper
            ),
            (TokenTree::Group { stream: inner, .. }, _) => has_helper_attribute(inner, helper),
            _ => false,
        })
}

/// The function-like flavor replaces the invocation with computed tokens, and
/// its spans choose which identifiers overlap the caller's scope.
pub fn function_like_macro_computes_replacement_tokens() {
    let output = function_like_double(tokens("21")).expect("valid literal");
    assert_eq!(output.to_string(), "42");

    let caller_visible = TokenTree::ident("tmp", Span::call_site());
    let macro_private = TokenTree::ident("tmp", Span::mixed_site());
    assert_eq!(caller_visible.span(), Span::call_site());
    assert_eq!(macro_private.span(), Span::mixed_site());
}

/// The attribute flavor receives two inputs and replaces the item wholesale.
/// The item input includes any other attributes on the item.
pub fn attribute_macro_receives_attribute_and_whole_item() {
    let attribute = tokens("\"logged\"");
    let item = tokens("# [ inline ] fn work ( ) -> u32 { 1 }");
    let item_rendered = item.to_string();
    let output = attribute_macro(attribute, item);
    let rendered = output.to_string();

    assert!(rendered.contains("const ATTRIBUTE_ARG : & str = \"logged\" ;"));
    assert!(rendered.contains(&item_rendered));
    assert!(rendered.ends_with("const EPILOGUE : & str = \"done\" ;"));
    assert!(rendered.find("ATTRIBUTE_ARG").unwrap() < rendered.find("fn work").unwrap());
    assert!(rendered.find("fn work").unwrap() < rendered.find("EPILOGUE").unwrap());
}

/// A derive macro can only append after the original item and cannot take
/// arguments.
pub fn derive_macro_appends_only_and_cannot_replace_or_take_arguments() {
    let item = tokens("struct Meters ( u32 ) ;");
    let output = derive_model(&TokenStream::new(), &item).expect("valid derive input");

    assert_eq!(&output.as_slice()[..item.len()], item.as_slice());
    assert!(output.len() > item.len());
    assert!(output.to_string().contains("impl Meters"));

    let args = tokens("serde");
    assert!(derive_model(&args, &item).is_err());
}

/// Helper attributes live inside the annotated item and act as markers for
/// the derive macro; they are not independent macros.
pub fn derive_macro_helper_attributes_are_markers() {
    let item = tokens("struct Config { # [ skip ] secret : u32 , shown : u32 }");
    assert!(has_helper_attribute(&item, "skip"));
    assert!(!has_helper_attribute(&item, "other"));

    let output = derive_model(&TokenStream::new(), &item).expect("valid derive input");
    assert_eq!(&output.as_slice()[..item.len()], item.as_slice());
    assert!(output.to_string().contains("impl Config"));
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn function_like_macro_computes_replacement_tokens_runs() {
        function_like_macro_computes_replacement_tokens();
    }

    #[test]
    fn attribute_macro_receives_attribute_and_whole_item_runs() {
        attribute_macro_receives_attribute_and_whole_item();
    }

    #[test]
    fn derive_macro_appends_only_and_cannot_replace_or_take_arguments_runs() {
        derive_macro_appends_only_and_cannot_replace_or_take_arguments();
    }

    #[test]
    fn derive_macro_helper_attributes_are_markers_runs() {
        derive_macro_helper_attributes_are_markers();
    }
}
