use std::cmp::Reverse;
use std::sync::LazyLock;

use ::regex::Regex;
use ::resolve_base::cached_regex::cached_regex;
use ::resolve_base::context::{file_lines, ResolutionContext};
use ::resolve_base::types::UnresolvedRef;
use ::shared::{Language, Node, NodeKind};

use super::{fixture_returned_class, is_fixture_in_reach_with};

static RECEIVER: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^[a-z_][A-Za-z0-9_]*$").ok());
static HEADER_END: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"\)\s*(?:->[^:]*)?:").ok());

const HEADER_LINES: usize = 5;

pub(crate) fn python_fixture_return_type(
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
    fixture_returned_class(fixtures.first()?, ctx)
}
