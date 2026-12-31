use std::collections::HashSet;

use super::{IndexedProject, SegmentMatch};
use ::shared::{Node, NodeKind};

impl IndexedProject {
    pub fn segment_matches(&self, words: &[String], limit: usize) -> Result<Vec<SegmentMatch>, String> {
        let proposed = {
            let catalog = self.catalog()?;
            catalog.segment_seed_names(words)
        };
        verify_segment_names(proposed, limit, |name| {
            self.graph.store().nodes_by_name(name).map_err(|e| e.to_string())
        })
    }
}

pub(super) fn verify_segment_names(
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
