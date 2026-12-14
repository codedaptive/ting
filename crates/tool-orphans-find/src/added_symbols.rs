//! `added_symbols`: the candidates a diff added (fork orphans.ts `findOrphans`, "which symbols were added").

use tool_orphans_mentions::contains_word;
use tool_orphans_model::{OrphansIo, OrphansStore};
use std::collections::HashMap;
use graph_data::GraphError;
use tool_orphans_model::OrphanNode;
use tool_support_diff::{ChangeStatus, ChangedFile};

/// The candidates `changed` added, and how many modified or renamed files with a candidate in range had a pre-image
/// that could not be read.
/// A candidate is added when its file is added; or its declaration line lies inside one of the file's changed ranges
/// (a modified or renamed file with no ranges counts as changed throughout) and its name is not a whole word of the
/// file's pre-image. With no pre-image, the range test alone decides. Deleted files add nothing.
pub(super) fn added_symbols(
    store: &dyn OrphansStore,
    changed: &[ChangedFile],
    io: &dyn OrphansIo,
) -> Result<(Vec<OrphanNode>, usize), GraphError> {
    let mut added = Vec::new();
    let mut pre_image_unread = 0;
    for file in changed {
        match file.status {
            ChangeStatus::Deleted => continue,
            ChangeStatus::Added => {
                added.extend(store.symbols_overlapping(&file.path, 1, u32::MAX)?.into_iter().filter(is_candidate));
                continue;
            }
            ChangeStatus::Modified | ChangeStatus::Renamed => {}
        }
        let in_range = declared_in_ranges(store, file)?;
        if in_range.is_empty() {
            continue;
        }
        match io.pre_image(file.old_path.as_deref().unwrap_or(&file.path)) {
            None => {
                pre_image_unread += 1;
                added.extend(in_range);
            }
            Some(pre) => added.extend(in_range.into_iter().filter(|n| !contains_word(&pre, &n.name))),
        }
    }
    Ok((added, pre_image_unread))
}

fn is_candidate(n: &OrphanNode) -> bool {
    CANDIDATE_KINDS.contains(&n.kind.as_str())
}

/// The file's candidates whose declaration line lies inside one of its ranges (`symbols_overlapping` answers by
/// overlap), each once, in first-seen order; every candidate of the file when it has no ranges.
fn declared_in_ranges(store: &dyn OrphansStore, file: &ChangedFile) -> Result<Vec<OrphanNode>, GraphError> {
    let mut nodes: Vec<OrphanNode> = Vec::new();
    let mut at: HashMap<String, usize> = HashMap::new();
    let mut put = |n: OrphanNode| match at.get(&n.id) {
        Some(&i) => nodes[i] = n,
        None => {
            at.insert(n.id.clone(), nodes.len());
            nodes.push(n);
        }
    };
    if file.ranges.is_empty() {
        store.symbols_overlapping(&file.path, 1, u32::MAX)?.into_iter().filter(is_candidate).for_each(&mut put);
    }
    for range in &file.ranges {
        for n in store.symbols_overlapping(&file.path, range.start, range.end)? {
            let start = n.start_line;
            if is_candidate(&n) && start >= range.start && start <= range.end {
                put(n);
            }
        }
    }
    Ok(nodes)
}

/// Node kinds checked for orphans: declarations a caller names. Variables, constants, fields and properties are not
/// checked, because reads of them are under-edged in the index and most would be false orphans.
pub const CANDIDATE_KINDS: [&str; 11] = [
    "function",
    "method",
    "class",
    "struct",
    "interface",
    "trait",
    "protocol",
    "enum",
    "type_alias",
    "component",
    "union",
];
