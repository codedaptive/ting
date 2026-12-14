//! Parse a native declaration and collect its inheritance links.
use extract_base::tree_sitter::inheritance_links;
mod parse;
mod lookup;
use parse::with_syntax;
use lookup::find_text;

use ::shared_model::EdgeKind;
use ::shared_model::Language;

use extract_base::tree_sitter::WalkSource;


/// Each link's name, kind and position node kind for the child of `kind` written as `text`, under `parent` (the
/// child's own parent when none is given).
pub fn links_under(
    grammar: &str,
    language: Language,
    source: &str,
    (kind, text): (&str, &str),
    parent: Option<&str>,
) -> Vec<(String, EdgeKind, String)> {
    let mut answer: Option<Vec<(String, EdgeKind, String)>> = None;
    with_syntax(grammar, source, |root| {
        let child = find_text(root, kind, text, source).expect("the fixture writes the clause");
        let parent_kind = parent.or_else(|| child.parent().map(|p| p.kind())).unwrap_or_default();
        let links = inheritance_links(parent_kind, child, &WalkSource::utf8(source), language);
        answer = Some(
            links
                .into_iter()
                .map(|(name, edge, at)| (name, edge, at.kind().to_string()))
                .collect(),
        );
    });
    answer.expect("the fixture parsed")
}

/// Each link's name and kind for the child of `kind` written as `text`, under its own parent.
pub fn links(grammar: &str, language: Language, source: &str, kind: &str, text: &str) -> Vec<(String, EdgeKind)> {
    links_under(grammar, language, source, (kind, text), None)
        .into_iter()
        .map(|(name, edge, _)| (name, edge))
        .collect()
}

pub fn named(entries: &[(&str, EdgeKind)]) -> Vec<(String, EdgeKind)> {
    entries.iter().map(|(name, edge)| (name.to_string(), *edge)).collect()
}
