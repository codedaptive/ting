//! The callers a `callers` answer shows within its limit, and whether the limit cut it (SPEC-ting-server rules
//! 45 and 46).

use cli_nav_support::js_slice_end;
use cli_nav_traversal::GraphAnswer;
use ::shared_model::Node;
use std::collections::HashSet;

/// The callers `answer` shows and the limit it was cut at, if it was. Text (`json` false), which prints each
/// definition's list and no union: every definition's first `answer.number` callers in order, cut when some
/// definition's total passes the limit. JSON, which prints the union: every definition's first `answer.number`
/// callers, then the union's, deduplicated by id in first-seen order, cut when the union's total passes the limit,
/// as the MCP JSON answer does (tool-nav `callers_json_answer`). A total passes the limit as JavaScript's
/// `total > limit` compares them.
pub(super) fn callers_cut<'a>(answer: &'a GraphAnswer<'_>, json: bool) -> (Vec<&'a Node>, Option<f64>) {
    let limit = answer.number;
    let within = |nodes: &'a [Node]| &nodes[..js_slice_end(nodes.len(), limit)];
    let lists = answer.collected.iter().map(|entry| within(&entry.nodes));
    if !json {
        let cut = answer.collected.iter().any(|entry| passes(entry.nodes.len(), limit));
        return (lists.flatten().collect(), cut.then_some(limit));
    }
    let mut seen = HashSet::new();
    let shown = lists.chain([within(&answer.union.nodes)]).flatten().filter(|node| seen.insert(&node.id)).collect();
    (shown, passes(answer.union.nodes.len(), limit).then_some(limit))
}

/// JavaScript's `total > limit`: the count as a number, compared as a double.
fn passes(total: usize, limit: f64) -> bool {
    total as f64 > limit
}
