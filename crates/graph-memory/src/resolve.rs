use crate::{MemoryGraph, Result};
use graph_api::{StoreBatch, TopLevelSignatureReads};
use shared_model::{Edge, Language, NodeKind, UnresolvedReference};
use store_tails::reference_name_tail;
use store_types::ResolveBatchReport;

impl MemoryGraph {
    /// Apply all three changes under the same lock, distinguishing rows even when their keys coincide.
    pub fn persist_resolve_batch(
        &self,
        edges: &[Edge],
        resolved: &[i64],
        failed: &[UnresolvedReference],
    ) -> Result<ResolveBatchReport> {
        self.commit(|rows| {
            let written = rows.write(&StoreBatch { edges, ..Default::default() });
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
            ResolveBatchReport { written, deleted, parked }
        })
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
