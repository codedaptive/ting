use std::collections::BTreeMap;

use ::shared::{FileRecord, Node, UnresolvedReference};
use ::store::{DominantFileResult, FileReads, GraphError, StoreError, SyncReads};

use tool_support_folder::*;

/// The counts store answers, and the metadata the walk wrote; `metadata_error` fails every metadata read.
#[derive(Default)]
struct Reads {
    failed_parse: usize,
    no_extractor: BTreeMap<String, usize>,
    fallback_only: BTreeMap<String, usize>,
    metadata: BTreeMap<String, String>,
    metadata_error: bool,
}

impl FileReads for Reads {
    fn all_files(&self) -> Result<Vec<FileRecord>, GraphError> {
        Ok(Vec::new())
    }
    fn file_by_path(&self, _path: &str) -> Result<Option<FileRecord>, GraphError> {
        Ok(None)
    }
    fn file_hashes(&self) -> Result<Vec<(String, String)>, GraphError> {
        Ok(Vec::new())
    }
    fn cobol_files_by_stem(&self, _member: &str) -> Result<Vec<Node>, GraphError> {
        Ok(Vec::new())
    }
    fn dominant_file(&self) -> Result<Option<DominantFileResult>, GraphError> {
        Ok(None)
    }
    fn failed_parse_count(&self) -> Result<usize, GraphError> {
        Ok(self.failed_parse)
    }
    fn no_extractor_counts_by_extension(&self) -> Result<BTreeMap<String, usize>, GraphError> {
        Ok(self.no_extractor.clone())
    }
    fn fallback_only_counts_by_extension(&self) -> Result<BTreeMap<String, usize>, GraphError> {
        Ok(self.fallback_only.clone())
    }
}

impl SyncReads for Reads {
    fn metadata(&self, key: &str) -> Result<Option<String>, GraphError> {
        if self.metadata_error {
            return Err(GraphError::ReadOnly);
        }
        Ok(self.metadata.get(key).cloned())
    }
    fn distinct_node_names(&self) -> Result<Vec<String>, GraphError> {
        Ok(Vec::new())
    }
    fn pending_references_in_files_after(
        &self,
        _: &[String],
        _: i64,
        _: usize,
        _: Option<bool>,
    ) -> Result<Vec<UnresolvedReference>, GraphError> {
        Ok(Vec::new())
    }
    fn has_synthesized_edges_touching_file(&self, _: &str) -> Result<bool, GraphError> {
        Ok(false)
    }
    fn was_synthesis_input(&self, _: &str) -> Result<bool, GraphError> {
        Ok(false)
    }
}

fn map(pairs: &[(&str, usize)]) -> BTreeMap<String, usize> {
    pairs.iter().map(|(key, count)| (key.to_string(), *count)).collect()
}

fn metadata(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs.iter().map(|(key, value)| (key.to_string(), value.to_string())).collect()
}

#[path = "stored_not_indexed_counts_source.rs"]
mod source;
