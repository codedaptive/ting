//! `is_go_true_alias`: whether a Go `type_alias` node is a true alias (fork 4fdda779,
//! callback-synthesizer.ts:1038-1041, `isGoTrueAlias`).

use std::sync::LazyLock;

use regex::Regex;
use ::resolve_base_model::context::ResolutionContext;
use ::shared_model::Node;

use crate::go_declaration_text::go_declaration_text;

// `type A = B`, or `A = B` inside a `type ( ... )` group, type parameters allowed before the `=`. The fork's `\w` is
// ASCII. A compile error reads every declaration as a defined type.
static TRUE_ALIAS: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"^\s*(?:type\s+)?[A-Za-z_][A-Za-z0-9_]*\s*(?:\[[^\]]*\]\s*)?="));

/// Whether the node's declaration (`go_declaration_text`) is a true alias, `type A = B`, rather than a defined type,
/// `type A B`.
pub(crate) fn is_go_true_alias(n: &Node, ctx: &dyn ResolutionContext) -> bool {
    TRUE_ALIAS.as_ref().is_ok_and(|r| r.is_match(&go_declaration_text(n, ctx)))
}
