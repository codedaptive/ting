// codechi:test rit
//! `fts_candidate_page`: the FTS candidates in bm25 then row order, `offset` skipped, then at most the page size
//! `take` gives (read lazily, after the sidecar reads; None is the fork's caught FTS error: no candidates).

use super::candidate::Candidate;
use super::candidate_filters::CandidateFilters;
use super::fts_candidate_page::fts_candidate_page;
use super::node_catalog::NodeCatalog;
use super::rank_fixture::{ids, node, RankIndex};
use ::shared::Node;

fn page_of(
    index: &mut RankIndex,
    layer_ids: &[String],
    take: impl FnOnce() -> Option<usize>,
    offset: usize,
) -> Result<Vec<Candidate>, String> {
    let mut catalog = NodeCatalog::default();
    catalog.refresh(&index.store).unwrap();
    let reader = index.reader.as_mut().expect("a sidecar");
    let filters = CandidateFilters::default();
    fts_candidate_page(
        &index.store,
        &catalog,
        reader,
        "alpha",
        layer_ids,
        &filters,
        take,
        offset,
    )
}

fn page(index: &mut RankIndex, take: usize, offset: usize) -> Vec<Candidate> {
    page_of(index, &[], || Some(take), offset).unwrap()
}

/// Three hits of equal bm25 (same token counts), so in row order, and one miss.
fn nodes() -> [Node; 4] {
    [
        node("1", "alpha", "a.rs"),
        node("2", "alphaB", "a.rs"),
        node("3", "alphaC", "a.rs"),
        node("4", "other", "a.rs"),
    ]
}

#[test]
fn rit_no_page_size_gives_no_candidates_and_keeps_the_reader_usable() {
    let mut index = RankIndex::new("fts-page-none", &nodes(), true);
    assert_eq!(page_of(&mut index, &[], || None, 0), Ok(vec![]));
    assert!(index.reader.is_some());
    assert_eq!(ids(&page(&mut index, usize::MAX, 0), |c| &c.id), ["1", "2", "3"]);
}

#[test]
fn rit_take_and_offset_page_the_hits_as_given() {
    let mut index = RankIndex::new("fts-page", &nodes(), true);
    assert_eq!(ids(&page(&mut index, usize::MAX, 0), |c| &c.id), ["1", "2", "3"]);
    // No over-fetch of its own: `take` is the page.
    assert_eq!(ids(&page(&mut index, 2, 0), |c| &c.id), ["1", "2"]);
    assert_eq!(ids(&page(&mut index, 1, 1), |c| &c.id), ["2"]);
    assert!(page(&mut index, 0, 0).is_empty());
}
