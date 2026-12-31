use ::shared::Edge;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use super::replace_synthesized_rows::replace_synthesized_rows;
use super::SynthesisReplaceReport;

impl Store {
    pub fn replace_synthesized_edges_at(
        &self,
        paths: &[&str],
        edges: &[Edge],
        input_files: &[&str],
    ) -> Result<SynthesisReplaceReport, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.layered_replace_synthesized(Some(paths), edges, input_files);
        }
        self.write_transaction(|rows| replace_synthesized_rows(rows, Some(paths), edges, input_files))
    }
}
