//! A dependency-free model of the procedural-macro token API.
//!
//! The book describes the heart of procedural macros as [`TokenStream`], which
//! can be iterated to get individual [`TokenTree`]s. A `TokenTree` is either a
//! single token—an identifier, punctuation, or a literal—or a nested
//! `TokenStream` enclosed in a delimiter, and every token carries a [`Span`].
//!
//! This module models those pieces for the rest of the section: parsing a
//! string into tokens (`FromStr`), manually constructing tokens, extending a
//! stream (`Extend`), pretty-printing (`Display`), and resolving a variable
//! through a span. It is a study model, not the compiler's `proc_macro` crate.

use std::fmt;
use std::str::FromStr;

/// A delimiter around a nested [`TokenStream`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Delimiter {
    /// `(...)`.
    Parenthesis,
    /// `{...}`.
    Brace,
    /// `[...]`.
    Bracket,
}

impl Delimiter {
    /// The opening delimiter character.
    pub const fn open(self) -> char {
        match self {
            Self::Parenthesis => '(',
            Self::Brace => '{',
            Self::Bracket => '[',
        }
    }

    /// The closing delimiter character.
    pub const fn close(self) -> char {
        match self {
            Self::Parenthesis => ')',
            Self::Brace => '}',
            Self::Bracket => ']',
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SpanKind {
    CallSite,
    MixedSite,
}

/// Where a token originated, used both for diagnostics and for identifier
/// hygiene.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    kind: SpanKind,
}

impl Span {
    /// Resolve identifiers at the macro call site, so they overlap with the
    /// caller's scope.
    pub const fn call_site() -> Self {
        Self {
            kind: SpanKind::CallSite,
        }
    }

    /// Resolve (variable) identifiers at the macro definition site, matching
    /// `macro_rules!`'s mixed hygiene.
    pub const fn mixed_site() -> Self {
        Self {
            kind: SpanKind::MixedSite,
        }
    }

    /// The model's variable-resolution rule: a call-site span looks only in
    /// the caller's scope, while a mixed-site span looks only in the macro
    /// definition's scope. The real `Span::mixed_site` uses the definition
    /// site for variables and the call site for types, modules, and the rest.
    pub fn resolve_variable(
        self,
        name: &str,
        call_scope: &[&str],
        definition_scope: &[&str],
    ) -> Resolution {
        match self.kind {
            SpanKind::CallSite => {
                if call_scope.contains(&name) {
                    Resolution::CallSite
                } else {
                    Resolution::Unresolved
                }
            }
            SpanKind::MixedSite => {
                if definition_scope.contains(&name) {
                    Resolution::DefinitionSite
                } else {
                    Resolution::Unresolved
                }
            }
        }
    }
}

/// The scope a model identifier resolves to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Resolution {
    /// Resolved to a binding at the macro call site.
    CallSite,
    /// Resolved to a binding at the macro definition site.
    DefinitionSite,
    /// Not visible in the span's scope.
    Unresolved,
}

/// Either a single token or a delimited nested [`TokenStream`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TokenTree {
    /// An identifier token with its span.
    Ident(String, Span),
    /// A punctuation token with its span.
    Punct(char, Span),
    /// A literal token with its span.
    Literal(String, Span),
    /// A nested stream enclosed in one of `()`, `{}`, or `[]`.
    Group {
        /// The delimiter that encloses `stream`.
        delimiter: Delimiter,
        /// The tokens inside the delimiter.
        stream: TokenStream,
        /// The group's span.
        span: Span,
    },
}

impl TokenTree {
    /// Constructs an identifier token.
    pub fn ident(name: impl Into<String>, span: Span) -> Self {
        Self::Ident(name.into(), span)
    }

    /// Constructs a punctuation token.
    pub fn punct(ch: char, span: Span) -> Self {
        Self::Punct(ch, span)
    }

    /// Constructs a literal token.
    pub fn literal(text: impl Into<String>, span: Span) -> Self {
        Self::Literal(text.into(), span)
    }

    /// Constructs a delimited group.
    pub fn group(delimiter: Delimiter, stream: TokenStream, span: Span) -> Self {
        Self::Group {
            delimiter,
            stream,
            span,
        }
    }

    /// The span attached to this token or group.
    pub fn span(&self) -> Span {
        match self {
            Self::Ident(_, span)
            | Self::Punct(_, span)
            | Self::Literal(_, span)
            | Self::Group { span, .. } => *span,
        }
    }
}

/// An iterable sequence of [`TokenTree`]s.
///
/// ```
/// use rust_for_rustaceans::macros::procedural_macros::token_model::TokenStream;
///
/// let stream: TokenStream = "x - (a.b + 4)".parse().unwrap();
/// assert_eq!(stream.len(), 3);
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TokenStream {
    trees: Vec<TokenTree>,
}

impl TokenStream {
    /// An empty token stream.
    pub fn new() -> Self {
        Self::default()
    }

    /// Builds a stream from already-constructed token trees.
    pub fn from_trees(trees: Vec<TokenTree>) -> Self {
        Self { trees }
    }

    /// The token trees as a slice, for pattern matching and searching.
    pub fn as_slice(&self) -> &[TokenTree] {
        &self.trees
    }

    /// The number of top-level token trees.
    pub fn len(&self) -> usize {
        self.trees.len()
    }

    /// Whether the stream contains no top-level token trees.
    pub fn is_empty(&self) -> bool {
        self.trees.is_empty()
    }

    /// Iterates the top-level token trees.
    pub fn iter(&self) -> impl Iterator<Item = &TokenTree> {
        self.trees.iter()
    }

    /// Appends one token tree.
    pub fn push(&mut self, tree: TokenTree) {
        self.trees.push(tree);
    }
}

impl Extend<TokenTree> for TokenStream {
    fn extend<T: IntoIterator<Item = TokenTree>>(&mut self, iter: T) {
        self.trees.extend(iter);
    }
}

impl Extend<TokenStream> for TokenStream {
    fn extend<T: IntoIterator<Item = TokenStream>>(&mut self, iter: T) {
        for stream in iter {
            self.trees.extend(stream.trees);
        }
    }
}

impl FromIterator<TokenTree> for TokenStream {
    fn from_iter<T: IntoIterator<Item = TokenTree>>(iter: T) -> Self {
        Self::from_trees(iter.into_iter().collect())
    }
}

impl<'a> IntoIterator for &'a TokenStream {
    type Item = &'a TokenTree;
    type IntoIter = std::slice::Iter<'a, TokenTree>;

    fn into_iter(self) -> Self::IntoIter {
        self.trees.iter()
    }
}

impl IntoIterator for TokenStream {
    type Item = TokenTree;
    type IntoIter = std::vec::IntoIter<TokenTree>;

    fn into_iter(self) -> Self::IntoIter {
        self.trees.into_iter()
    }
}

impl fmt::Display for TokenTree {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Ident(name, _) | Self::Literal(name, _) => f.write_str(name),
            Self::Punct(ch, _) => write!(f, "{ch}"),
            Self::Group {
                delimiter, stream, ..
            } => {
                write!(f, "{}{}{}", delimiter.open(), stream, delimiter.close())
            }
        }
    }
}

impl fmt::Display for TokenStream {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (index, tree) in self.trees.iter().enumerate() {
            if index > 0 {
                f.write_str(" ")?;
            }
            write!(f, "{tree}")?;
        }
        Ok(())
    }
}

impl FromStr for TokenStream {
    type Err = String;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        Parser::new(input, Span::call_site()).parse_stream(None)
    }
}

/// Finds the identifier that follows `keyword` at the top level of `stream`.
///
/// A small helper for the section's models, e.g. extracting `Meters` from
/// `struct Meters { ... }` or `hello` from `fn hello() {}`.
pub fn ident_after(stream: &TokenStream, keyword: &str) -> Option<String> {
    stream
        .as_slice()
        .windows(2)
        .find_map(|pair| match (&pair[0], &pair[1]) {
            (TokenTree::Ident(found, _), TokenTree::Ident(name, _)) if found == keyword => {
                Some(name.clone())
            }
            _ => None,
        })
}

struct Parser<'a> {
    chars: Vec<char>,
    pos: usize,
    span: Span,
    _input: &'a str,
}

impl<'a> Parser<'a> {
    fn new(input: &'a str, span: Span) -> Self {
        Self {
            chars: input.chars().collect(),
            pos: 0,
            span,
            _input: input,
        }
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn bump(&mut self) -> Option<char> {
        let ch = self.peek()?;
        self.pos += 1;
        Some(ch)
    }

    fn skip_whitespace(&mut self) {
        while self.peek().is_some_and(char::is_whitespace) {
            self.pos += 1;
        }
    }

    fn parse_stream(&mut self, closing: Option<char>) -> Result<TokenStream, String> {
        let mut trees = Vec::new();
        loop {
            self.skip_whitespace();

            let Some(ch) = self.peek() else {
                if let Some(close) = closing {
                    return Err(format!("unclosed delimiter: expected `{close}`"));
                }
                return Ok(TokenStream::from_trees(trees));
            };

            if Some(ch) == closing {
                self.pos += 1;
                return Ok(TokenStream::from_trees(trees));
            }

            if matches!(ch, ')' | '}' | ']') {
                return Err(format!("unexpected closing delimiter `{ch}`"));
            }

            if let Some((delimiter, close)) = opening_delimiter(ch) {
                self.pos += 1;
                let inner = self.parse_stream(Some(close))?;
                trees.push(TokenTree::group(delimiter, inner, self.span));
                continue;
            }

            if ch == '"' || ch == '\'' {
                let literal = self.parse_quoted(ch)?;
                trees.push(TokenTree::Literal(literal, self.span));
                continue;
            }

            if ch.is_alphabetic() || ch == '_' {
                let mut ident = String::new();
                while let Some(next) = self.peek() {
                    if next.is_alphanumeric() || next == '_' {
                        ident.push(next);
                        self.pos += 1;
                    } else {
                        break;
                    }
                }
                trees.push(TokenTree::Ident(ident, self.span));
                continue;
            }

            if ch.is_ascii_digit() {
                let mut literal = String::new();
                while let Some(next) = self.peek() {
                    if next.is_alphanumeric() || next == '_' || next == '.' {
                        literal.push(next);
                        self.pos += 1;
                    } else {
                        break;
                    }
                }
                trees.push(TokenTree::Literal(literal, self.span));
                continue;
            }

            self.pos += 1;
            trees.push(TokenTree::Punct(ch, self.span));
        }
    }

    fn parse_quoted(&mut self, quote: char) -> Result<String, String> {
        let mut literal = String::new();
        self.pos += 1;
        literal.push(quote);
        loop {
            let Some(ch) = self.bump() else {
                return Err("unterminated string or character literal".to_string());
            };
            literal.push(ch);
            if ch == '\\' {
                if let Some(escaped) = self.bump() {
                    literal.push(escaped);
                } else {
                    return Err("unterminated escape sequence".to_string());
                }
            } else if ch == quote {
                return Ok(literal);
            }
        }
    }
}

fn opening_delimiter(ch: char) -> Option<(Delimiter, char)> {
    match ch {
        '(' => Some((Delimiter::Parenthesis, ')')),
        '{' => Some((Delimiter::Brace, '}')),
        '[' => Some((Delimiter::Bracket, ']')),
        _ => None,
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn parsing_groups_tokens_into_token_trees() {
        let stream: TokenStream = "x - (a.b + 4)".parse().unwrap();
        assert_eq!(stream.len(), 3);
        assert!(matches!(
            &stream.as_slice()[0],
            TokenTree::Ident(name, _) if name == "x"
        ));
        assert!(matches!(&stream.as_slice()[1], TokenTree::Punct('-', _)));
        let TokenTree::Group {
            delimiter: Delimiter::Parenthesis,
            stream: inner,
            ..
        } = &stream.as_slice()[2]
        else {
            panic!("expected a parenthesized group");
        };
        assert_eq!(inner.len(), 5);
    }

    #[test]
    fn display_round_trips_through_from_str() {
        let original: TokenStream = "x + (a * b)".parse().unwrap();
        let displayed = original.to_string();
        assert_eq!(displayed, "x + (a * b)");
        let reparsed: TokenStream = displayed.parse().unwrap();
        assert_eq!(reparsed, original);
    }

    #[test]
    fn extend_appends_trees_and_streams() {
        let mut stream: TokenStream = "const A".parse().unwrap();
        let original_len = stream.len();
        stream.extend(TokenStream::from_trees(vec![TokenTree::punct(
            ';',
            Span::call_site(),
        )]));
        assert_eq!(stream.len(), original_len + 1);
        assert_eq!(stream.to_string(), "const A ;");

        let input: TokenStream = "fn body ( ) { }".parse().unwrap();
        let input_len = input.len();
        let mut prefixed: TokenStream = "const PROLOGUE ;".parse().unwrap();
        let prefix_len = prefixed.len();
        prefixed.extend(input);
        assert_eq!(prefixed.len(), prefix_len + input_len);
    }

    #[test]
    fn spans_select_the_scope_variables_resolve_in() {
        let call = Span::call_site();
        let mixed = Span::mixed_site();
        assert_eq!(
            call.resolve_variable("caller", &["caller"], &["macro_local"]),
            Resolution::CallSite
        );
        assert_eq!(
            mixed.resolve_variable("macro_local", &["caller"], &["macro_local"]),
            Resolution::DefinitionSite
        );
        assert_eq!(
            call.resolve_variable("macro_local", &["caller"], &["macro_local"]),
            Resolution::Unresolved
        );
        assert_eq!(
            mixed.resolve_variable("caller", &["caller"], &["macro_local"]),
            Resolution::Unresolved
        );
    }

    #[test]
    fn malformed_delimiters_and_literals_are_errors() {
        assert!("x (".parse::<TokenStream>().is_err());
        assert!("x )".parse::<TokenStream>().is_err());
        assert!("\"unterminated".parse::<TokenStream>().is_err());
    }

    #[test]
    fn ident_after_finds_the_following_identifier() {
        let stream: TokenStream = "struct Meters { value : u32 }".parse().unwrap();
        assert_eq!(ident_after(&stream, "struct").as_deref(), Some("Meters"));
        assert_eq!(ident_after(&stream, "fn"), None);
    }
}
