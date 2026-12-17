use crate::{MemoryGraph, Result};
use graph_data::StoreBatch;
use graph_api::TopLevelSignatureReads;
use shared_model::{Edge, Language, NodeKind, UnresolvedReference};
use reference_data::reference_name_tail;
use graph_data::ResolveBatchReport;

impl MemoryGraph {
    /// Apply all three changes under the same lock, distinguishing rows even when their keys coincide.
    pub fn persist_resolve_batch(
        &self,
        edges: &[Edge],
        resolved: &[i64],
        failed: &[UnresolvedReference],
    ) -> Result<ResolveBatchReport> {
        let mut rows = self.rows();
        let start = rows.edges.len();
        let content = rows.content;
        rows.revision += 1;
        let written = rows.write(&StoreBatch { edges, ..Default::default() });
        // Only edge inserts can exhaust the batch budget. Restore them before touching references.
        if written.edges > self.resolution_capacity {
            rows.edges.truncate(start);
            rows.content = content;
            rows.revision -= 1;
            return Err(graph_data::GraphError::Backend("resolution capacity exceeded".into()));
        }
        let before = rows.references.len();
        rows.references.retain(|r| !r.value.row_id.is_some_and(|id| resolved.contains(&id)));
        let deleted = before - rows.references.len();
        let mut parked = 0;
        for reference in failed {
            let Some(id) = reference.row_id else { continue };
            if let Some(row) = rows.references.iter_mut().find(|r| r.value.row_id == Some(id)) {
                row.parked = Some(reference_name_tail(&reference.reference_name, Some(reference.reference_kind.as_str())));
                parked += 1;
            }
        }
        if deleted + parked > 0 {
            rows.content = rows.revision;
        }
        Ok(ResolveBatchReport { written, deleted, parked })
    }
}

impl TopLevelSignatureReads for MemoryGraph {
    fn top_level_signatures_mentioning(
        &self,
        kinds: &[NodeKind],
        languages: &[Language],
        names: &[&str],
    ) -> Result<Vec<String>> {
        let mut matches = self.matching(|n| {
            n.qualified_name == n.name && kinds.contains(&n.kind) && languages.contains(&n.language)
                && n.signature.as_ref().is_some_and(|s| names.iter().any(|name| s.contains(name)))
        });
        matches.sort_by_key(|n| n.kind.as_str());
        Ok(matches.into_iter().filter_map(|n| n.signature).collect())
    }
}
