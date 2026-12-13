use crate::LayeredStore;
use shared::EdgeKind;
use shared::Language;
use shared::NodeKind;
use std::collections::BTreeMap;
use store_counts::merge_extension_counts;
use store_kit::StoreError;
use store_merge::merged_value_counts;
use store_graph_adapter::native::CountReads;
use store_graph_adapter::native::FailedParseCountAt;
use store_types::GraphCounts;

/// Each count runs the pin check (`shadowed_reads`) and answers the base's count, less the base rows the overlay
/// hides (`hidden_rows`; for nodes, every base node row `ShadowedReads` hides, replaced ones included), plus the overlay's count, less the overlay edges the base already holds (the stack shows
/// those once). Per-value counts answer in the single `Store`'s order (`merged_value_counts`). `parsed_file_counts`
/// delegates to `layered_parsed_file_counts`, which does not use `hidden_rows`: it reads the hidden base files alone.
impl CountReads for LayeredStore {
    fn counts(&self) -> Result<GraphCounts, StoreError> {
        let shadow = self.stack.shadowed_reads()?;
        let hidden = store_merge::hidden_rows(&self.stack, &shadow)?;
        let base = self.stack.base.counts()?;
        let overlay = self.stack.overlay.counts()?;
        Ok(GraphCounts {
            nodes: base.nodes.saturating_sub(shadow.nodes.len() + shadow.replaced.len()) + overlay.nodes,
            edges: (base.edges.saturating_sub(hidden.edges.len()) + overlay.edges)
                .saturating_sub(hidden.duplicate_edges.len()),
            files: base.files.saturating_sub(hidden.files.len()) + overlay.files,
            pending_references: base.pending_references.saturating_sub(hidden.pending_references)
                + overlay.pending_references,
        })
    }

    fn node_kind_counts(&self) -> Result<Vec<(NodeKind, usize)>, StoreError> {
        let shadow = self.stack.shadowed_reads()?;
        Ok(merged_value_counts(
            NodeKind::ALL,
            self.stack.base.node_kind_counts()?,
            shadow.nodes.iter().chain(&shadow.replaced).map(|node| node.kind),
            self.stack.overlay.node_kind_counts()?,
        ))
    }

    fn edge_kind_counts(&self) -> Result<Vec<(EdgeKind, usize)>, StoreError> {
        let shadow = self.stack.shadowed_reads()?;
        let hidden = store_merge::hidden_rows(&self.stack, &shadow)?;
        Ok(merged_value_counts(
            EdgeKind::ALL,
            self.stack.base.edge_kind_counts()?,
            hidden.edges.iter().chain(&hidden.duplicate_edges).map(|edge| edge.kind),
            self.stack.overlay.edge_kind_counts()?,
        ))
    }

    fn file_language_counts(&self) -> Result<Vec<(Language, usize)>, StoreError> {
        let shadow = self.stack.shadowed_reads()?;
        let hidden = store_merge::hidden_rows(&self.stack, &shadow)?;
        Ok(merged_value_counts(
            Language::ALL,
            self.stack.base.file_language_counts()?,
            hidden.files.iter().map(|file| file.language),
            self.stack.overlay.file_language_counts()?,
        ))
    }

    fn parsed_file_counts(&self) -> Result<Vec<(Language, usize, usize)>, StoreError> {
        store_merge::layered_parsed_file_counts(&self.stack)
    }
}

/// The merged view, after the pin check (`shadowed_reads`): a path the overlay shadows (a record, a tombstone or a
/// stat path) answers from the overlay alone, any other from the base. Every count and map is built this way.
impl FailedParseCountAt for LayeredStore {
    fn failed_parse_count_at(&self, paths: &[&str]) -> Result<usize, StoreError> {
        let shadow = self.stack.shadowed_reads()?;
        let unshadowed: Vec<&str> = paths.iter().copied().filter(|path| !shadow.hides_path(path)).collect();
        Ok(self.stack.base.failed_parse_count_at(&unshadowed)? + self.stack.overlay.failed_parse_count_at(paths)?)
    }

    fn no_extractor_count_at(&self, paths: &[&str]) -> Result<usize, StoreError> {
        let shadow = self.stack.shadowed_reads()?;
        let unshadowed: Vec<&str> = paths.iter().copied().filter(|path| !shadow.hides_path(path)).collect();
        Ok(self.stack.base.no_extractor_count_at(&unshadowed)? + self.stack.overlay.no_extractor_count_at(paths)?)
    }

    fn fallback_only_count_at(&self, paths: &[&str]) -> Result<usize, StoreError> {
        let shadow = self.stack.shadowed_reads()?;
        let unshadowed: Vec<&str> = paths.iter().copied().filter(|path| !shadow.hides_path(path)).collect();
        Ok(self.stack.base.fallback_only_count_at(&unshadowed)? + self.stack.overlay.fallback_only_count_at(paths)?)
    }

    fn no_extractor_counts_by_extension_at(&self, paths: &[&str]) -> Result<BTreeMap<String, usize>, StoreError> {
        let shadow = self.stack.shadowed_reads()?;
        let unshadowed: Vec<&str> = paths.iter().copied().filter(|path| !shadow.hides_path(path)).collect();
        let mut counts = self.stack.base.no_extractor_counts_by_extension_at(&unshadowed)?;
        merge_extension_counts(&mut counts, self.stack.overlay.no_extractor_counts_by_extension_at(paths)?);
        Ok(counts)
    }

    fn fallback_only_counts_by_extension_at(&self, paths: &[&str]) -> Result<BTreeMap<String, usize>, StoreError> {
        let shadow = self.stack.shadowed_reads()?;
        let unshadowed: Vec<&str> = paths.iter().copied().filter(|path| !shadow.hides_path(path)).collect();
        let mut counts = self.stack.base.fallback_only_counts_by_extension_at(&unshadowed)?;
        merge_extension_counts(&mut counts, self.stack.overlay.fallback_only_counts_by_extension_at(paths)?);
        Ok(counts)
    }
}
