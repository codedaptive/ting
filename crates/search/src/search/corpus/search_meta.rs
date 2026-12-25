//! `SearchMeta`: the sidecar's one `search_meta` row.

/// The corpus totals FTS5's bm25() needs and the generations a reader checks on each use. The totals count live
/// nodes only, every node the store holds, so they are FTS5's row count and total size for the same rows. The Kit
/// exposes no length sum, and its tier counts include retired base nodes (docs/MOOT-KIT-ISSUES.md item 13).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct SearchMeta {
    /// Live nodes (FTS5's `xRowCount`).
    pub(super) documents: i64,
    /// Tokens in all columns of the live nodes (FTS5's `xColumnTotalSize(-1)`).
    pub(super) total_tokens: i64,
    pub(super) base_generation: i64,
    /// Bumped by every commit and every rebuild: a reader whose generation differs reloads the delta tier.
    pub(super) delta_generation: i64,
    /// The store counter the writer last said this sidecar matches; `None` when it never said, after a rebuild, and in
    /// a format-1 sidecar, which has no such column. Which counter it was taken from is `content_basis`.
    pub(super) store_revision: Option<u64>,
    /// True only when `store_revision` was written by `SearchWriter::stamp_content_revision`, so it is a
    /// `Store::content_revision` value (column `stamp_basis` = 1). False after `SearchWriter::stamp`, after a rebuild,
    /// and in a sidecar older than format 4, which has no such column: no basis named.
    pub(super) content_basis: bool,
}
