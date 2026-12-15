//! `SearchSink`: where the builder tells the search sidecar what the store now holds.

use std::path::Path;

use ::shared_model::Node;

/// The search sidecar as the builder sees it (design note `search-core-design.md`, "Writer = the builder"). The
/// tools lane's `SearchWriter` implements it and is the builder's sink; `NoSearchSink` is the sink of a build with no
/// sidecar, and `RecordingSearchSink` lets tests see the calls. The store is the truth: every call is made after the
/// store's own commit, and a failed call never fails the build or the sync that made it (it becomes a warning in the
/// result, and the builder discards the sidecar so the next writer it opens rebuilds it).
///
/// The sidecar keeps the store counter it last caught up with, and a marker naming whether that stamp is a
/// `Store::content_revision` value. `stamp` writes a stamp with no basis named (the marker cleared) and
/// `stamp_content_revision` one marked as `Store::content_revision`; `stamped` reads the stamp back whatever its basis
/// for the startup check (`check_search`: a stamp that differs from the store's counter means the sidecar missed a
/// write, and it is rebuilt), and `stamped_content_revision` reads it only when marked. Readers do not check the
/// marker. All have defaults for a sink that keeps no stamp (`NoSearchSink`): the writes do nothing, the reads answer
/// `None`, and `keeps_stamp` answers false.
pub trait SearchSink {
    /// Replace everything with `nodes`, every node the store holds: after a full index.
    fn rebuild(&mut self, nodes: &[Node]) -> Result<(), String>;
    /// `rebuild`, calling `progress` from inside the work so a caller that must show liveness during a long rebuild
    /// (a watchdog on a cold index) can. The default ignores `progress` and calls `rebuild`.
    fn rebuild_with_progress(
        &mut self,
        nodes: &[Node],
        _progress: &mut dyn FnMut(),
    ) -> Result<(), String> {
        self.rebuild(nodes)
    }
    /// Start one sync batch.
    fn begin(&mut self) -> Result<(), String>;
    /// The file at `path` (root-relative) now has exactly `nodes`.
    fn replace_file(&mut self, path: &str, nodes: &[Node]) -> Result<(), String>;
    /// The file at `path` is no longer indexed.
    fn remove_file(&mut self, path: &str) -> Result<(), String>;
    /// End the batch `begin` started.
    fn commit(&mut self) -> Result<(), String>;
    /// The index at `db_path` was deleted: delete the sidecar beside it.
    fn discard(&mut self, db_path: &Path) -> Result<(), String>;
    /// Inside a batch: the sidecar now holds what the store held at `revision` (a store counter read after the
    /// store's commits), with no basis named: the marker is cleared. Kept when the batch commits. The default (a sink
    /// that keeps no stamp) does nothing.
    fn stamp(&mut self, _revision: u64) -> Result<(), String> {
        Ok(())
    }
    /// The revision the last committed stamp wrote, by `stamp` or `stamp_content_revision`; `None` when the sidecar
    /// keeps no stamp (the default) or none was written.
    fn stamped(&mut self) -> Result<Option<u64>, String> {
        Ok(None)
    }
    /// `stamp`, with the stamp marked as taken from `Store::content_revision` (read after the store's commits). The
    /// default (a sink that keeps no stamp) does nothing.
    fn stamp_content_revision(&mut self, _content_revision: u64) -> Result<(), String> {
        Ok(())
    }
    /// The `Store::content_revision` the last committed stamp wrote: the stamp only when it is marked as that
    /// counter's (`stamp_content_revision` wrote it), else `None`. The default (a sink that keeps no stamp) answers
    /// `None`.
    fn stamped_content_revision(&mut self) -> Result<Option<u64>, String> {
        Ok(None)
    }
    /// Whether this sink keeps a stamp at all, so a `None` from `stamped` or `stamped_content_revision` means none was
    /// written rather than none can be. The default (a sink that keeps no stamp) answers false.
    fn keeps_stamp(&self) -> bool {
        false
    }
}

/// Exercise a fresh sink through the same transactions used by indexing.
#[cfg(feature = "contracts")]
pub mod contracts;
