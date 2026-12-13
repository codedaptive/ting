//! The class a pytest fixture returns, for a test parameter of its name.

use std::cmp::Reverse;
use std::sync::LazyLock;

use ::regex::Regex;
use resolve_base_cache::cached_regex::cached_regex;
use resolve_base_model::context::{file_lines, ResolutionContext};
use resolve_base_model::types::UnresolvedRef;
use shared_model::{Language, Node, NodeKind};

use crate::is_fixture_in_reach_with::is_fixture_in_reach_with;

/// Fork `^[a-z_]\w*$` (name-matcher.ts:4744), `\w` ASCII as in JavaScript.
static RECEIVER: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^[a-z_][A-Za-z0-9_]*$").ok());
/// Fork `\)\s*(?:->[^:]*)?:` (name-matcher.ts:4755): where a `def` header ends.
static HEADER_END: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"\)\s*(?:->[^:]*)?:").ok());
/// Fork `^\s*(?:return|yield)\s+([A-Za-z_][\w.]*)\s*(\()?` with the `m` flag (name-matcher.ts:4764), `\w` ASCII.
static RETURNED: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"(?m)^\s*(?:return|yield)\s+([A-Za-z_][A-Za-z0-9_.]*)\s*(\()?").ok()
});

/// How many lines from the `def` line on are read as the caller's header (fork `startLine - 1 .. startLine + 4`).
const HEADER_LINES: usize = 5;

/// The class the pytest fixture named `receiver` returns, when `receiver` is a parameter of the function or method
/// that holds `r` (fork `pythonFixtureReturnType`, name-matcher.ts:4743-4774, without its per-context memo). The
/// receiver is a name starting lower-case or `_`, not `self`/`cls`, found as a parameter in the caller's header (its
/// first five lines joined, cut where the header ends). The fixture is the Python function of that name in reach of
/// `r`'s file (`is_fixture_in_reach_with`, reading its lines with `file_lines`): the one in that file first, then the
/// longest path (the nearest `conftest.py`). `None` when any of that fails, or the fixture returns no class
/// (`returned_class`).
pub fn python_fixture_return_type(
    receiver: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<String> {
    if !RECEIVER.as_ref()?.is_match(receiver) || receiver == "self" || receiver == "cls" {
        return None;
    }
    let caller = ctx.get_node_by_id(&r.from_node_id)?;
    if !matches!(caller.kind, NodeKind::Function | NodeKind::Method) {
        return None;
    }
    let lines = file_lines(ctx, &caller.file_path).unwrap_or_default();
    let from = (caller.start_line as usize).saturating_sub(1).min(lines.len());
    let header = lines[from..(from + HEADER_LINES).min(lines.len())].join(" ");
    let signature = HEADER_END.as_ref()?.split(&header).next().unwrap_or("");
    let param = cached_regex(&format!(
        r"[(,]\s*{}\s*(?:[:=,)]|$)",
        ::regex::escape(receiver)
    ))?;
    if !param.is_match(signature) {
        return None;
    }
    let mut fixtures: Vec<Node> = ctx
        .get_nodes_by_name(receiver)
        .into_iter()
        .filter(|n| {
            n.kind == NodeKind::Function
                && n.language == Language::Python
                && is_fixture_in_reach_with(n, &r.file_path, ctx, &|path, walk| {
                    walk(&file_lines(ctx, path).unwrap_or_default())
                })
        })
        .collect();
    fixtures.sort_by_key(|n| (n.file_path != r.file_path, Reverse(n.file_path.len())));
    returned_class(fixtures.first()?, ctx)
}

/// The class the fixture's body returns or yields (fork name-matcher.ts:4762-4768). The body is the lines after the
/// `def` line through the node's end line; its first `return`/`yield` of a name decides: `Cls(…)` directly, or a local
/// that the body assigns `Cls(…)`. The last dotted name must start upper-case, so `return make()` gives `None`.
fn returned_class(fixture: &Node, ctx: &dyn ResolutionContext) -> Option<String> {
    let lines = file_lines(ctx, &fixture.file_path).unwrap_or_default();
    let to = (fixture.end_line as usize).min(lines.len());
    let body = lines[(fixture.start_line as usize).min(to)..to].join("\n");
    let returned = RETURNED.as_ref()?.captures(&body)?;
    let class = if returned.get(2).is_some() {
        returned[1].to_string()
    } else {
        let local = cached_regex(&format!(
            r"(?m)^\s*{}\s*=\s*([A-Za-z_][A-Za-z0-9_.]*)\s*\(",
            ::regex::escape(&returned[1])
        ))?;
        local.captures(&body)?[1].to_string()
    };
    let last = class.rsplit('.').next()?;
    last.starts_with(|c: char| c.is_ascii_uppercase())
        .then(|| last.to_string())
}
