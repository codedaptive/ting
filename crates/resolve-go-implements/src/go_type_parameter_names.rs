//! `go_type_parameter_names`: the type parameters a Go type declares (fork 4fdda779,
//! callback-synthesizer.ts:1030-1036, `goTypeParameterNames`).

use std::sync::LazyLock;

use regex::Regex;
use ::resolve_base_model::context::ResolutionContext;
use ::shared_model::Node;

use crate::go_declaration_text::go_declaration_text;
use crate::go_list_items::go_list_items;

// The declaration up to its type parameter list's `[`, and an item's leading name. The fork's `\w` is ASCII.
// A compile error reads no parameters.
static OPEN: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"^\s*(?:type\s+)?[A-Za-z_][A-Za-z0-9_]*\s*\["));
static NAME: LazyLock<Result<Regex, regex::Error>> = LazyLock::new(|| Regex::new(r"^[A-Za-z_][A-Za-z0-9_]*"));

/// The names of the type parameters the node's declaration lists, read off its first three lines
/// (`go_declaration_text`): `K` and `V` of `type Cache[K comparable, V any] struct`, and of `type Pair[K, V any]`.
/// Empty for a declaration with no type parameter list, or one that does not close within those lines.
pub(crate) fn go_type_parameter_names(n: &Node, ctx: &dyn ResolutionContext) -> Vec<String> {
    let (Ok(open), Ok(name)) = (OPEN.as_ref(), NAME.as_ref()) else {
        return Vec::new();
    };
    let text = go_declaration_text(n, ctx);
    let Some(bracket) = open.find(&text) else {
        return Vec::new();
    };
    let Some((items, _)) = go_list_items(&text, bracket.end() - 1) else {
        return Vec::new();
    };
    items.iter().filter_map(|item| name.find(item)).map(|m| m.as_str().to_string()).collect()
}
