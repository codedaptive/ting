use std::collections::BTreeSet;

use ::shared::{Language, NodeKind};

use super::hidden_totals::HiddenTotals;
use super::merged_hidden_parsed::merged_hidden_parsed;
use super::layered_store::LayeredStore;
use super::shadowed_reads::ShadowedReads;
use crate::database::base::store_error::StoreError;

impl LayeredStore {
    pub(super) fn layered_parsed_file_counts(&self) -> Result<Vec<(Language, usize, usize)>, StoreError> {
        self.clear_caches_on_reconnect();
        if let Some(hidden) = self.stored_hidden_totals()? {
            return self.merge_parsed_counts(&hidden);
        }
        let shadow = self.shadowed_reads()?;
        let build = || self.merge_parsed_counts(&self.hidden_parsed_counts(&shadow)?);
        match self.shadow_cache.key_of(&shadow) {
            Some(key) => self.parsed_counts_memo.get_or_build(key, build),
            None => build(),
        }
    }

    fn merge_parsed_counts(&self, hidden: &HiddenTotals) -> Result<Vec<(Language, usize, usize)>, StoreError> {
        Ok(merged_hidden_parsed(
            self.base.parsed_file_counts()?,
            hidden,
            self.overlay.parsed_file_counts()?,
        ))
    }

    pub(super) fn hidden_parsed_counts(&self, shadow: &ShadowedReads) -> Result<HiddenTotals, StoreError> {
        let mut hidden = HiddenTotals::default();
        for path in &shadow.paths {
            let Some(file) = self.base.file_by_path(path)? else { continue };
            let symbols = if shadow.hides_content(path) {
                shadow.nodes.iter().any(|node| node.file_path == file.path && node.kind != NodeKind::File)
            } else {
                let symbols = self.base.nodes_by_file(path)?.iter().any(|node| node.kind != NodeKind::File);
                if let Some(language) = self.stat_record_parsed(path, symbols)? {
                    *hidden.parsed.entry(language).or_default() -= 1;
                }
                symbols
            };
            *hidden.parsed_files.entry(file.language).or_default() += 1;
            if file.node_count > 1 || symbols {
                *hidden.parsed.entry(file.language).or_default() += 1;
            }
        }
        for language in self.replaced_unparsed(shadow)? {
            *hidden.parsed.entry(language).or_default() += 1;
        }
        hidden.parsed.retain(|_, count| *count != 0);
        Ok(hidden)
    }

    fn stat_record_parsed(&self, path: &str, symbols: bool) -> Result<Option<Language>, StoreError> {
        if !symbols {
            return Ok(None);
        }
        Ok(self.overlay.file_by_path(path)?.filter(|record| record.node_count <= 1).map(|record| record.language))
    }

    fn replaced_unparsed(&self, shadow: &ShadowedReads) -> Result<Vec<Language>, StoreError> {
        let paths: BTreeSet<&str> = shadow
            .replaced
            .iter()
            .map(|node| node.file_path.as_str())
            .filter(|path| !shadow.paths.contains(*path))
            .collect();
        let mut unparsed = Vec::new();
        for path in paths {
            let Some(file) = self.base.file_by_path(path)? else { continue };
            if file.node_count > 1 {
                continue;
            }
            let nodes = self.base.nodes_by_file(path)?;
            let symbols: Vec<&str> =
                nodes.iter().filter(|node| node.kind != NodeKind::File).map(|node| node.id.as_str()).collect();
            if !symbols.is_empty() && symbols.iter().all(|id| shadow.hides_node_row(id)) {
                unparsed.push(file.language);
            }
        }
        Ok(unparsed)
    }
}
