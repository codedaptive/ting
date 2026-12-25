//! `SearchWriter` as the builder's `SearchSink`.

use std::path::Path;

use super::search_writer::SearchWriter;
use ::shared::Node;
use crate::SearchSink;

/// The sync lane calls the sidecar through `SearchSink`; each call is the writer's method of the same name,
/// `rebuild_with_progress`, `stamp`, `stamped`, `stamp_content_revision` and `stamped_content_revision` included (the
/// trait's defaults ignore progress and keep no stamp). The writer keeps the stamp, and its marker when the stamp was
/// taken with `stamp_content_revision`, so `keeps_stamp` answers true.
impl SearchSink for SearchWriter {
    fn rebuild(&mut self, nodes: &[Node]) -> Result<(), String> {
        SearchWriter::rebuild(self, nodes)
    }

    fn rebuild_with_progress(
        &mut self,
        nodes: &[Node],
        progress: &mut dyn FnMut(),
    ) -> Result<(), String> {
        SearchWriter::rebuild_with_progress(self, nodes, progress)
    }

    fn begin(&mut self) -> Result<(), String> {
        SearchWriter::begin(self)
    }

    fn replace_file(&mut self, path: &str, nodes: &[Node]) -> Result<(), String> {
        SearchWriter::replace_file(self, path, nodes)
    }

    fn remove_file(&mut self, path: &str) -> Result<(), String> {
        SearchWriter::remove_file(self, path)
    }

    fn commit(&mut self) -> Result<(), String> {
        SearchWriter::commit(self)
    }

    fn discard(&mut self, search_path: &Path) -> Result<(), String> {
        SearchWriter::discard(self, search_path)
    }

    fn stamp(&mut self, revision: u64) -> Result<(), String> {
        SearchWriter::stamp(self, revision)
    }

    fn stamped(&mut self) -> Result<Option<u64>, String> {
        SearchWriter::stamped(self)
    }

    fn stamp_content_revision(&mut self, content_revision: u64) -> Result<(), String> {
        SearchWriter::stamp_content_revision(self, content_revision)
    }

    fn stamped_content_revision(&mut self) -> Result<Option<u64>, String> {
        SearchWriter::stamped_content_revision(self)
    }

    fn keeps_stamp(&self) -> bool {
        true
    }
}
