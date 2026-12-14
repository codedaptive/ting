use super::in_degree::in_degree;
use ::shared::Node;
use graph_api::IndexRead;
use ::store::StoreError;
use crate::fresh::PathChecks;
use crate::lookup::enclosing_node;
use crate::result::GrepGroup;
use crate::result::GrepHit;
use crate::result::GrepSymbolRef;
use ::tool_support::text_search::RawHit;
use std::collections::{hash_map::Entry, HashMap};

/// Port of grep-core.ts `groupHits`: attribute fresh hits and preserve group creation order.
pub(crate) fn group_hits(
    store: &dyn IndexRead,
    kept: &[RawHit],
    strict: bool,
    checks: &PathChecks,
) -> Result<Vec<GrepGroup>, StoreError> {
    let mut nodes = HashMap::new();
    let mut indices = HashMap::new();
    let mut groups: Vec<GrepGroup> = Vec::new();
    for hit in kept {
        let changed = checks.changed.contains(&hit.path);
        let node = if changed {
            None
        } else {
            // One store read per fresh path, rather than loading its nodes for every hit.
            let file_nodes = match nodes.entry(&hit.path) {
                Entry::Occupied(entry) => entry.into_mut(),
                Entry::Vacant(entry) => entry.insert(store.nodes_by_file(&hit.path)?),
            };
            enclosing_node(
                file_nodes,
                hit.line,
                if checks.line_only.contains(&hit.path) {
                    None
                } else {
                    hit.column
                },
            )
        };
        let key = node.map_or_else(
            || format!("{}:{}", if changed { "stale" } else { "file" }, hit.path),
            |node| node.id.clone(),
        );
        let index = match indices.entry(key) {
            Entry::Occupied(entry) => *entry.get(),
            Entry::Vacant(entry) => {
                let index = groups.len();
                groups.push(new_group(store, node, &hit.path, strict, changed)?);
                entry.insert(index);
                index
            }
        };
        groups[index].hits.push(GrepHit {
            line: hit.line,
            text: hit.text.clone(),
            cut_surrogate: hit.cut_surrogate,
        });
    }
    Ok(groups)
}

fn new_group(
    store: &dyn IndexRead,
    node: Option<&Node>,
    path: &str,
    strict: bool,
    stale: bool,
) -> Result<GrepGroup, StoreError> {
    let counts = match node {
        Some(node) => in_degree(store, node)?,
        None => Default::default(),
    };
    Ok(GrepGroup {
        symbol: node.map(|node| {
            let name = node.qualified_name.replace("::", ".");
            GrepSymbolRef {
                id: format!("{}#{name}", node.file_path),
                name,
                kind: node.kind.to_string(),
                path: node.file_path.clone(),
                span: format!("L{}-L{}", node.start_line, node.end_line),
            }
        }),
        path: path.to_owned(),
        in_degree: if strict {
            counts.all - counts.questionable
        } else {
            counts.all
        },
        hits: Vec::new(),
        questionable_in_degree: (!strict && counts.questionable > 0).then_some(counts.questionable),
        stale,
    })
}
