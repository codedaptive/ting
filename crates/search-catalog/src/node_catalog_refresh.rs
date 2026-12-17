//! `NodeCatalog::refresh`.

use super::node_catalog::NodeCatalog;
use ::graph_data::CatalogNode;
use graph_api::{CatalogReads, IndexLayer, SegmentVocabReads};
use std::collections::BTreeMap;

/// Nodes read per `node_catalog_after` page: large enough that a 200k-node index is 40 reads, small enough that a
/// page never holds much memory twice.
const PAGE: usize = 5_000;

/// Full reads tried before giving up while writes keep landing between the first page and the last.
const ATTEMPTS: usize = 3;

impl NodeCatalog {
    /// Bring the catalog up to the store: one `Store::revision` read when nothing was committed since the last load,
    /// else the whole catalog again, page by page in row order, and the whole segment vocabulary
    /// (`load_segment_vocab`). The store's pages are separate reads, so the revision is read before the first page
    /// and after the vocabulary's last, and the read is repeated while it moved (at most three times; then an error,
    /// and the catalog keeps its old rows and vocabulary).
    pub fn refresh(&mut self, store: &(impl IndexLayer + CatalogReads), vocabulary: &dyn SegmentVocabReads) -> Result<(), String> {
        let current = revision(store)?;
        if self.revision == Some(current) {
            return Ok(());
        }
        let mut before = current;
        for _ in 0..ATTEMPTS {
            let rows = all_pages(store)?;
            let vocab = load_segment_vocab(vocabulary)?;
            let after = revision(store)?;
            if after == before {
                *self = NodeCatalog::from_rows(rows, vocab, Some(after));
                return Ok(());
            }
            before = after;
        }
        Err(format!(
            "node catalog: the index changed during each of {ATTEMPTS} reads"
        ))
    }
}

fn revision(store: &dyn IndexLayer) -> Result<u64, String> {
    store
        .revision()
        .map_err(|err| format!("node catalog: reading the revision: {err}"))
}

/// Every catalog row, in row order.
fn all_pages(store: &dyn CatalogReads) -> Result<Vec<CatalogNode>, String> {
    let mut rows: Vec<CatalogNode> = Vec::new();
    loop {
        let after = rows.last().map_or(0, |row| row.row_id);
        let page = store
            .node_catalog_after(after, PAGE)
            .map_err(|err| format!("node catalog: reading a page: {err}"))?;
        if page.is_empty() {
            return Ok(rows);
        }
        rows.extend(page);
    }
}

/// Pairs read per `name_segment_vocab_after` page, the same size as the node catalog's pages.
const VOCAB_PAGE: usize = 5_000;

/// Every `(segment, name)` pair of the vocabulary, as segment to its names in read order (name ascending). Each page
/// starts after the last pair of the one before; an empty page ends the read. The vocabulary keeps a name until it is
/// pruned, so names whose nodes are gone are included, as the fork's `name_segment_vocab` reads return them.
pub(super) fn load_segment_vocab(
    reads: &dyn SegmentVocabReads,
) -> Result<BTreeMap<String, Vec<String>>, String> {
    let mut vocab: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut last: Option<(String, String)> = None;
    loop {
        let page = reads
            .name_segment_vocab_after(
                last.as_ref().map(|(s, n)| (s.as_str(), n.as_str())),
                VOCAB_PAGE,
            )
            .map_err(|err| format!("segment vocabulary: reading a page: {err}"))?;
        let Some(next) = page.last().cloned() else {
            return Ok(vocab);
        };
        for (segment, name) in page {
            vocab.entry(segment).or_default().push(name);
        }
        last = Some(next);
    }
}
