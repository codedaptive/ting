//! `collect_implementations`: each group's subtypes (fork 4fdda779 src/bin/codegraph.ts:2940-2966).

use super::collected_implementations::CollectedImplementations;
use super::implementation_row::ImplementationRow;
use ::graph::graph::test_code::is_test_code;
use ::graph::graph::type_hierarchy::TypeHierarchy;
use ::shared::{Language, Node};
use std::collections::HashMap;

/// Lists each group's subtypes within `depth`, in the hierarchy's order, from the hierarchy of the group's first
/// node. A Rust subtype is test code when it sits in a `#[cfg(test)]` module, which only its file shows, so each
/// Rust file's source is read at most once across all groups (a failed read is remembered as `None`).
pub(super) fn collect_implementations(
    groups: Vec<Vec<Node>>,
    depth: u32,
    hierarchy_of: &mut dyn FnMut(&Node) -> Option<TypeHierarchy>,
    source_of: &mut dyn FnMut(&str) -> Option<String>,
) -> Vec<CollectedImplementations> {
    let mut sources: HashMap<String, Option<String>> = HashMap::new();
    let mut collected = Vec::with_capacity(groups.len());
    for group in groups {
        let Some(hierarchy) = hierarchy_of(&group[0]) else {
            collected.push(CollectedImplementations { group, rows: Vec::new(), direct_subtypes: 0, bounded: false });
            continue;
        };
        let entries: Vec<_> = hierarchy.descendants.into_iter().filter(|entry| entry.depth <= depth).collect();
        let mut names = HashMap::from([(group[0].id.clone(), group[0].name.clone())]);
        names.extend(entries.iter().map(|entry| (entry.node.id.clone(), entry.node.name.clone())));
        let mut rows = Vec::with_capacity(entries.len());
        for entry in entries {
            let source = match entry.node.language {
                Language::Rust => sources
                    .entry(entry.node.file_path.clone())
                    .or_insert_with(|| source_of(&entry.node.file_path))
                    .as_deref(),
                _ => None,
            };
            rows.push(ImplementationRow {
                test: is_test_code(&entry.node, source),
                via: (entry.depth > 1).then(|| names.get(&entry.parent_id).cloned()).flatten(),
                relation: entry.relation,
                depth: entry.depth,
                synthesized: entry.synthesized,
                node: entry.node,
            });
        }
        collected.push(CollectedImplementations {
            group,
            rows,
            direct_subtypes: hierarchy.direct_subtypes,
            bounded: hierarchy.bounded,
        });
    }
    collected
}
