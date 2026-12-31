use std::collections::HashMap;

use ::shared::Language;

use super::layered_store::LayeredStore;
use crate::database::base::StoreError;
use crate::database::layered::CatalogReads;
use crate::database::reads::resolution_edge::ResolutionEdge;

const CATALOG_PAGE: usize = 1000;

impl LayeredStore {
    pub(in crate::database) fn layered_resolution_edges_by_source_language(
        &self,
        language: Language,
    ) -> Result<Vec<ResolutionEdge>, StoreError> {
        self.shadowed_reads()?;
        let mut sources = HashMap::new();
        let mut after = 0;
        loop {
            let page = self.node_catalog_after(after, CATALOG_PAGE)?;
            let Some(last) = page.last() else { break };
            after = last.row_id;
            let full = page.len() == CATALOG_PAGE;
            sources.extend(page.into_iter().filter(|row| row.language == language)
                .map(|row| (row.id, (row.file_path, row.language))));
            if !full {
                break;
            }
        }
        self.layered_resolution_edges_from_sources(&sources)
    }
}
