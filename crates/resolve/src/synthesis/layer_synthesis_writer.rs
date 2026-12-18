use std::collections::BTreeSet;

use ::shared::Edge;
use ::store::StoreError;

pub trait LayerSynthesisWriter {
    fn replace_synthesized_edges_for_paths(
        &self,
        paths: &BTreeSet<String>,
        edges: &[Edge],
        input_files: &[&str],
    ) -> Result<(), StoreError>;
}
