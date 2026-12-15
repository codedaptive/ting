//! `NoSearchSink`: a search sidecar that does nothing.

use std::path::Path;

use search_sink_api::SearchSink;
use shared_model::Node;

/// Accepts every call and does nothing: the sink for a build with no search sidecar.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NoSearchSink;

impl SearchSink for NoSearchSink {
    fn rebuild(&mut self, _nodes: &[Node]) -> Result<(), String> {
        Ok(())
    }

    fn begin(&mut self) -> Result<(), String> {
        Ok(())
    }

    fn replace_file(&mut self, _path: &str, _nodes: &[Node]) -> Result<(), String> {
        Ok(())
    }

    fn remove_file(&mut self, _path: &str) -> Result<(), String> {
        Ok(())
    }

    fn commit(&mut self) -> Result<(), String> {
        Ok(())
    }

    fn discard(&mut self, _db_path: &Path) -> Result<(), String> {
        Ok(())
    }
}
