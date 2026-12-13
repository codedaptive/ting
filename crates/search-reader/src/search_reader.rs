//! `SearchReader`: the server's side of the search sidecar.

use super::reader_view::ReaderView;
use super::refresh_view::refresh_view;
use persistence_kit::{RowStore, SqliteStorage};
use search_bm25::Fts5CorpusStats;
use std::path::PathBuf;
use std::sync::Arc;

/// Reads the search sidecar of one index while the builder writes it. It writes no rows and no schema: it never calls
/// the Kit's `open` (as `Store::open_reader` does not, docs/MOOT-KIT-ISSUES.md item 3), opens the Kit's tiers
/// read-only to build in-memory snapshots and drops their stores after loading. It holds no transaction between
/// calls, so it never blocks the writer (WAL). Each use checks the generations in `search_meta` first (`refresh`)
/// and reloads only the tier that changed. Calls run one at a time (`&mut self`); a server that wants searches side
/// by side opens several readers.
pub struct SearchReader {
    /// The sidecar file.
    pub(super) sidecar: PathBuf,
    /// The identity of the file opened (`file_identity`), to notice a discard.
    pub(super) identity: (u64, u64),
    /// The sidecar's storage, held (never called) because it owns the connection `rows` runs on.
    pub(super) _storage: SqliteStorage,
    /// The Kit's row interface on the sidecar file.
    pub(super) rows: Arc<dyn RowStore>,
    /// What the last `refresh` read; `None` until the first.
    pub(super) view: Option<ReaderView>,
}

impl SearchReader {
    /// Bring the reader up to the sidecar's current generations (`refresh_view`): unchanged generations cost one row
    /// read, and only a tier whose generation changed is loaded again. Every other call does this first; calling it
    /// alone loads a new tier ahead of the next search.
    ///
    /// An error when the sidecar was discarded (open a new reader, which answers `None` until the writer has a corpus
    /// again) or kept changing through every attempt.
    pub fn refresh(&mut self) -> Result<(), String> {
        refresh_view(
            &self.sidecar,
            self.identity,
            self.rows.as_ref(),
            &mut self.view,
        )
        .map(|_| ())
    }

    /// The store revision the writer last stamped on the sidecar (`SearchWriter::stamp` or
    /// `SearchWriter::stamp_content_revision`; the basis marker is not consulted), after a generation check
    /// (`refresh`). `None` when it was never stamped, was rebuilt since, is a format-1 sidecar, or cannot be read now
    /// (discarded, or changing through every attempt): in each case the sidecar vouches for no revision.
    pub fn store_revision(&mut self) -> Option<u64> {
        refresh_view(
            &self.sidecar,
            self.identity,
            self.rows.as_ref(),
            &mut self.view,
        )
        .ok()?
        .meta
        .store_revision
    }

    /// The corpus totals FTS5's bm25() reads, after a generation check (`refresh_view`): live nodes and their tokens
    /// in all columns, kept by the writer in `search_meta` (the Kit gives no length sum, docs/MOOT-KIT-ISSUES.md
    /// item 13).
    pub fn corpus_stats(&mut self) -> Result<Fts5CorpusStats, String> {
        let view = refresh_view(
            &self.sidecar,
            self.identity,
            self.rows.as_ref(),
            &mut self.view,
        )?;
        Ok(Fts5CorpusStats {
            rows: view.meta.documents,
            tokens: view.meta.total_tokens,
        })
    }
}
