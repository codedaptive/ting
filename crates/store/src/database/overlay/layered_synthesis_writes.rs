use ::shared::Edge;

use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;
use crate::database::layered::SynthesisWrites;
use crate::database::synthesis::SynthesisReplaceReport;

impl SynthesisWrites for LayeredStore {
    fn replace_synthesized_edges(
        &self,
        edges: &[Edge],
        input_files: &[&str],
    ) -> Result<SynthesisReplaceReport, StoreError> {
        self.layered_replace_synthesized(None, edges, input_files)
    }
}
