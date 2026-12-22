use std::collections::HashMap;

use ::shared::Language;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::query::projected::projected;
use crate::database::query::text_column::text_column;
use crate::database::query::text_eq::text_eq;
use crate::database::reads::resolution_edge::ResolutionEdge;
use crate::database::reads::resolution_edges_from_sources::resolution_edges_from_sources;

impl Store {
    pub fn resolution_edges_by_source_language(
        &self,
        language: Language,
    ) -> Result<Vec<ResolutionEdge>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.layered_resolution_edges_by_source_language(language);
        }
        let rows = self.rows();
        let rows = rows.as_ref();
        let predicate = text_eq("nodes", "language", language.as_str());
        let mut sources = HashMap::new();
        for row in projected(rows, "nodes", &["id", "file_path"], &predicate)? {
            sources.insert(
                text_column(&row, "id")?.to_owned(),
                (text_column(&row, "file_path")?.to_owned(), language),
            );
        }
        resolution_edges_from_sources(rows, &sources)
    }
}
