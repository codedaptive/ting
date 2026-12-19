use std::collections::BTreeSet;

use ::shared::{Language, NodeKind};

use super::layered_store::LayeredStore;
use super::shadowed_reads::ShadowedReads;
use crate::database::base::store_error::StoreError;

impl LayeredStore {
    pub(super) fn layered_parsed_file_counts(&self) -> Result<Vec<(Language, usize, usize)>, StoreError> {
        let shadow = self.shadowed_reads()?;
        let build = || self.merge_parsed_counts(&shadow);
        match self.shadow_cache.key_of(&shadow) {
            Some(key) => self.parsed_counts_memo.get_or_build(key, build),
            None => build(),
        }
    }

    fn merge_parsed_counts(&self, shadow: &ShadowedReads) -> Result<Vec<(Language, usize, usize)>, StoreError> {
        let mut counts = self.base.parsed_file_counts()?;
        let mut stat_parsed = Vec::new();
        for path in &shadow.paths {
            let Some(file) = self.base.file_by_path(path)? else { continue };
            let symbols = if shadow.hides_content(path) {
                shadow.nodes.iter().any(|node| node.file_path == file.path && node.kind != NodeKind::File)
            } else {
                let symbols = self.base.nodes_by_file(path)?.iter().any(|node| node.kind != NodeKind::File);
                stat_parsed.extend(self.stat_record_parsed(path, symbols)?);
                symbols
            };
            if let Some(entry) = counts.iter_mut().find(|entry| entry.0 == file.language) {
                entry.1 = entry.1.saturating_sub(1);
                entry.2 = entry.2.saturating_sub(usize::from(file.node_count > 1 || symbols));
            }
        }
        for (language, files, parsed) in self.overlay.parsed_file_counts()? {
            match counts.iter_mut().find(|entry| entry.0 == language) {
                Some(entry) => {
                    entry.1 += files;
                    entry.2 += parsed;
                }
                None => counts.push((language, files, parsed)),
            }
        }
        for language in stat_parsed {
            if let Some(entry) = counts.iter_mut().find(|entry| entry.0 == language) {
                entry.2 += 1;
            }
        }
        for language in self.replaced_unparsed(shadow)? {
            if let Some(entry) = counts.iter_mut().find(|entry| entry.0 == language) {
                entry.2 = entry.2.saturating_sub(1);
            }
        }
        counts.retain(|entry| entry.1 > 0);
        counts.sort_by(|a, b| a.0.as_str().cmp(b.0.as_str()));
        Ok(counts)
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
