use ::shared::{EdgeKind, Language, NodeKind};

use super::layered_store::LayeredStore;
use super::merged_hidden_graph::merged_hidden_graph;
use super::merged_hidden_values::merged_hidden_values;
use super::merged_value_counts::merged_value_counts;
use super::remaining::remaining;
use crate::database::base::store_error::StoreError;
use crate::database::counts::GraphCounts;
use crate::database::layered::CountReads;

impl CountReads for LayeredStore {
    fn counts(&self) -> Result<GraphCounts, StoreError> {
        if let Some(hidden) = self.stored_hidden_totals()? {
            return Ok(merged_hidden_graph(self.base.counts()?, &hidden, self.overlay.counts()?));
        }
        let shadow = self.shadowed_reads()?;
        let base = self.base.counts()?;
        let overlay = self.overlay.counts()?;
        let (hidden_edges, duplicate_edges) = self.hidden_edges_and_duplicates(&shadow)?;
        let hidden_files = self.hidden_file_counts(&shadow)?;
        let hidden_pending = self.hidden_pending_count(&shadow, base.pending_references)?;
        Ok(GraphCounts {
            nodes: base.nodes.saturating_sub(shadow.nodes.len() + shadow.replaced.len()) + overlay.nodes,
            edges: (base.edges.saturating_sub(hidden_edges.len()) + overlay.edges)
                .saturating_sub(duplicate_edges.len()),
            files: base.files.saturating_sub(hidden_files.iter().map(|(_, count)| count).sum()) + overlay.files,
            pending_references: base.pending_references.saturating_sub(hidden_pending)
                + overlay.pending_references,
        })
    }

    fn pending_references_count(&self) -> Result<usize, StoreError> {
        self.require_current_pin()?;
        let base_pending = self.base.pending_references_count()?;
        if base_pending == 0 {
            return self.overlay.pending_references_count();
        }
        if let Some(hidden) = self.stored_hidden_totals()? {
            return Ok(remaining(base_pending, hidden.pending) + self.overlay.pending_references_count()?);
        }
        let shadow = self.shadowed_reads()?;
        Ok(base_pending.saturating_sub(self.hidden_pending_count(&shadow, base_pending)?)
            + self.overlay.pending_references_count()?)
    }

    fn node_kind_counts(&self) -> Result<Vec<(NodeKind, usize)>, StoreError> {
        if let Some(hidden) = self.stored_hidden_totals()? {
            return Ok(merged_hidden_values(
                NodeKind::ALL,
                self.base.node_kind_counts()?,
                &hidden.nodes,
                self.overlay.node_kind_counts()?,
            ));
        }
        let shadow = self.shadowed_reads()?;
        Ok(merged_value_counts(
            NodeKind::ALL,
            self.base.node_kind_counts()?,
            shadow.nodes.iter().chain(&shadow.replaced).map(|node| node.kind),
            self.overlay.node_kind_counts()?,
        ))
    }

    fn edge_kind_counts(&self) -> Result<Vec<(EdgeKind, usize)>, StoreError> {
        if let Some(hidden) = self.stored_hidden_totals()? {
            return Ok(merged_hidden_values(
                EdgeKind::ALL,
                self.base.edge_kind_counts()?,
                &hidden.edges,
                self.overlay.edge_kind_counts()?,
            ));
        }
        let shadow = self.shadowed_reads()?;
        let (hidden_edges, duplicate_edges) = self.hidden_edges_and_duplicates(&shadow)?;
        Ok(merged_value_counts(
            EdgeKind::ALL,
            self.base.edge_kind_counts()?,
            hidden_edges.iter().chain(&duplicate_edges).map(|edge| edge.kind),
            self.overlay.edge_kind_counts()?,
        ))
    }

    fn file_language_counts(&self) -> Result<Vec<(Language, usize)>, StoreError> {
        if let Some(hidden) = self.stored_hidden_totals()? {
            return Ok(merged_hidden_values(
                Language::ALL,
                self.base.file_language_counts()?,
                &hidden.files,
                self.overlay.file_language_counts()?,
            ));
        }
        let shadow = self.shadowed_reads()?;
        let hidden_files = self.hidden_file_counts(&shadow)?;
        Ok(merged_value_counts(
            Language::ALL,
            self.base.file_language_counts()?,
            hidden_files.into_iter().flat_map(|(language, count)| std::iter::repeat_n(language, count)),
            self.overlay.file_language_counts()?,
        ))
    }

    fn parsed_file_counts(&self) -> Result<Vec<(Language, usize, usize)>, StoreError> {
        self.layered_parsed_file_counts()
    }
}
