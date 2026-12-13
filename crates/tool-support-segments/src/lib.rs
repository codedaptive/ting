//! Verify segment proposals against the current definitions.
use shared::{Node, NodeKind};
use std::collections::HashSet;
mod segment_match;
pub use segment_match::SegmentMatch;

/// Walks `proposed` in order until `limit` matches are kept: a repeated name is skipped without a lookup, a name
/// with no nodes or only file and import nodes is skipped (vocabulary rows are proposals; a deletion leaves them
/// behind), and a lookup error is returned at once. The representative is the first definition in lookup order.
pub fn verify_segment_names(
    proposed: Vec<String>,
    limit: usize,
    mut nodes_by_name: impl FnMut(&str) -> Result<Vec<Node>, String>,
) -> Result<Vec<SegmentMatch>, String> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for name in proposed {
        if out.len() >= limit {
            break;
        }
        if !seen.insert(name.clone()) {
            continue;
        }
        let nodes = nodes_by_name(&name)?;
        let Some(rep) = nodes.into_iter().find(|n| !matches!(n.kind, NodeKind::File | NodeKind::Import)) else {
            continue;
        };
        out.push(SegmentMatch { name, kind: rep.kind, file_path: rep.file_path, start_line: rep.start_line });
    }
    Ok(out)
}
