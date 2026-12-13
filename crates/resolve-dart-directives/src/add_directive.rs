//! `add_directive`: record one parsed Dart directive.

use std::collections::BTreeSet;

use crate::dart_directives::DartDirectives;
use crate::dart_namespace_directive::DartNamespaceDirective;
use crate::dart_part_of::DartPartOf;
use crate::directive_token::DirectiveToken;
use DirectiveToken::{Condition, Punctuation, Str, Word};
use crate::name_filter::NameFilter;

/// Record the directive `keyword` with `tokens` in `out` (fork `addDirective`, `dart-libraries.ts:251-309`); false
/// when the tokens are no such directive. `library` takes a dotted name; `part` a URI, `part of` a URI or a dotted
/// name; `import` and `export` a URI (adjacent literals joined), then in any order `if (…) 'alt.dart'` alternatives,
/// `as p`, and `show` / `hide` lists, which compose. Anything else (`deferred`) is skipped.
pub fn add_directive(out: &mut DartDirectives, keyword: &str, tokens: &[DirectiveToken]) -> bool {
    match keyword {
        "library" => dotted_name(tokens).map(|name| out.library_name = Some(name)).is_some(),
        "part" => add_part(out, tokens),
        _ => add_namespace(out, keyword == "import", tokens),
    }
}

/// A dotted library name (`app.named`), as the words and dots it is written with; `None` for any other token.
fn dotted_name(tokens: &[DirectiveToken]) -> Option<String> {
    tokens
        .iter()
        .map(|t| match t {
            Word(word) => Some(word.as_str()),
            Punctuation('.') => Some("."),
            _ => None,
        })
        .collect()
}

fn add_part(out: &mut DartDirectives, tokens: &[DirectiveToken]) -> bool {
    match tokens {
        [Word(of), Str(uri), ..] if of == "of" => out.part_of = Some(DartPartOf::Uri(uri.clone())),
        [Word(of), rest @ ..] if of == "of" => match dotted_name(rest).filter(|name| !name.is_empty()) {
            Some(name) => out.part_of = Some(DartPartOf::Name(name)),
            None => return false,
        },
        [Str(uri), ..] => out.parts.push(uri.clone()),
        _ => return false,
    }
    true
}

fn add_namespace(out: &mut DartDirectives, import: bool, tokens: &[DirectiveToken]) -> bool {
    let Some(Str(first)) = tokens.first() else {
        return false;
    };
    let mut uri = first.clone();
    let mut k = 1;
    // Adjacent literals are one string: `'package:a/' 'b.dart'`.
    while let Some(Str(more)) = tokens.get(k) {
        uri.push_str(more);
        k += 1;
    }
    let mut directive = DartNamespaceDirective { uris: vec![uri], prefix: None, filter: NameFilter::EVERY };
    while k < tokens.len() {
        match (&tokens[k], tokens.get(k + 1), tokens.get(k + 2)) {
            (Word(w), Some(Condition), Some(Str(alternative))) if w == "if" => {
                directive.uris.push(alternative.clone());
                k += 3;
            }
            (Word(w), Some(Word(prefix)), _) if w == "as" => {
                directive.prefix = Some(prefix.clone());
                k += 2;
            }
            (Word(w), _, _) if w == "show" || w == "hide" => {
                let (names, next) = combinator_names(tokens, k + 1);
                let combinator =
                    if w == "show" { NameFilter::new(Some(names), None) } else { NameFilter::new(None, Some(names)) };
                directive.filter = directive.filter.then(&combinator);
                k = next;
            }
            _ => k += 1,
        }
    }
    if import { out.imports.push(directive) } else { out.exports.push(directive) }
    true
}

/// The comma-separated names of a `show` / `hide` list starting at `k`, and the index past the list.
fn combinator_names(tokens: &[DirectiveToken], mut k: usize) -> (BTreeSet<String>, usize) {
    let mut names = BTreeSet::new();
    while let Some(Word(name)) = tokens.get(k) {
        names.insert(name.clone());
        if tokens.get(k + 1) != Some(&Punctuation(',')) {
            return (names, k + 1);
        }
        k += 2;
    }
    (names, k)
}
