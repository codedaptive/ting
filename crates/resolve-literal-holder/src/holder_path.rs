//! `holder_path`: the path an object-literal holder is reached by (fork name-matcher.ts:15656).

use crate::host_global_prefixes::HOST_GLOBAL_PREFIXES;
use shared_model::Node;


/// The last `::` segment of a qualified name (fork `lastQualifiedSegment`, name-matcher.ts:15646).
fn last_qualified_segment(qualified_name: &str) -> &str {
    qualified_name.rsplit("::").next().unwrap_or(qualified_name)
}

/// The path a constant or variable is reached by (fork `holderPath`, name-matcher.ts:15656-15659): its name, or, for
/// an object hung on a dotted path by assignment, that path with one leading `window.` or `globalThis.` dropped
/// (`window.App = {…}` defines the global `App`; `App.utils = {…}` is `App.utils`).
pub(crate) fn holder_path(n: &Node) -> String {
    let last = last_qualified_segment(&n.qualified_name);
    if !last.contains('.') {
        return n.name.clone();
    }
    HOST_GLOBAL_PREFIXES
        .iter()
        .find_map(|prefix| last.strip_prefix(prefix))
        .unwrap_or(last)
        .to_owned()
}
