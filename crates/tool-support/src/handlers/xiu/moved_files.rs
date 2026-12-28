use crate::folder::{sparse_hold_of, sparse_top_of, SparseHold};
use ::ccvcslib::{ChangeKind, ChangesSince, Revision, Vcs};
use ::shared::FileRecord;
use std::collections::HashSet;
use std::path::Path;

pub fn moved_files(vcs: &dyn Vcs, root: &Path, recorded: &str, used: &[FileRecord]) -> Vec<String> {
    if recorded.is_empty() {
        return Vec::new();
    }
    let Ok(Some(changes)) = vcs.changes(root, &ChangesSince::Revision(Revision(recorded.into()))) else {
        return Vec::new();
    };
    let listed: HashSet<&str> = changes
        .paths
        .iter()
        .flat_map(|changed| {
            let from = match &changed.kind {
                ChangeKind::Renamed { from } => Some(from.as_str()),
                _ => None,
            };
            std::iter::once(changed.path.as_str()).chain(from)
        })
        .collect();
    let mut matched = used.iter().filter(|record| listed.contains(record.path.as_str())).peekable();
    if matched.peek().is_none() {
        return Vec::new();
    }
    let top = sparse_top_of(vcs, root);
    matched
        .filter(|record| matches!(sparse_hold_of(vcs, &top, &record.path), SparseHold::Held))
        .map(|record| record.path.clone())
        .collect()
}
