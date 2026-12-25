// codechi:test rit

use super::candidate::Candidate;
use super::candidate_filters::CandidateFilters;
use super::fts_candidate_page::fts_candidate_page;
use super::node_catalog::NodeCatalog;
use super::Fts5CorpusStats;
use super::rank_fixture::{ids, node, RankIndex};
use ::shared::Node;

fn page_of(
    index: &mut RankIndex,
    layer_ids: &[String],
    view_totals: Option<Fts5CorpusStats>,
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
        view_totals,
        &filters,
        take,
        offset,
    )
}

fn page(index: &mut RankIndex, take: usize, offset: usize) -> Vec<Candidate> {
    page_of(index, &[], None, || Some(take), offset).unwrap()
}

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
    assert_eq!(page_of(&mut index, &[], None, || None, 0), Ok(vec![]));
    assert!(index.reader.is_some());
    assert_eq!(ids(&page(&mut index, usize::MAX, 0), |c| &c.id), ["1", "2", "3"]);
}

#[test]
fn rit_take_and_offset_page_the_hits_as_given() {
    let mut index = RankIndex::new("fts-page", &nodes(), true);
    assert_eq!(ids(&page(&mut index, usize::MAX, 0), |c| &c.id), ["1", "2", "3"]);
    assert_eq!(ids(&page(&mut index, 2, 0), |c| &c.id), ["1", "2"]);
    assert_eq!(ids(&page(&mut index, 1, 1), |c| &c.id), ["2"]);
    assert!(page(&mut index, 0, 0).is_empty());

    let nodes: Vec<Node> = (1..=4).map(|i| Node {
        start_line: i,
        ..node(&format!("n{i}"), "alpha", "same.rs")
    }).collect();
    for reversed in [false, true] {
        let mut rows = nodes.clone();
        if reversed { rows.reverse(); }
        let mut index = RankIndex::new("fts-page-tied-key", &rows, true);
        assert_eq!(ids(&page(&mut index, 2, 1), |c| &c.id), ["n2", "n3"], "reversed {reversed}");
    }
}

#[test]
fn rit_view_totals_replace_the_sidecar_totals_for_each_score() {
    let mut index = RankIndex::new("fts-page-totals", &nodes(), true);
    let own = index.reader.as_mut().unwrap().corpus_stats().unwrap();
    let plain = page(&mut index, 3, 0);
    assert_eq!(plain.len(), 3);
    assert_eq!(page_of(&mut index, &[], Some(own), || Some(3), 0).unwrap(), plain);

    let larger = Fts5CorpusStats {
        rows: own.rows * 100,
        tokens: own.tokens * 100,
    };
    let merged = page_of(&mut index, &[], Some(larger), || Some(3), 0).unwrap();
    assert_eq!(merged.len(), plain.len());
    for (hit, original) in merged.iter().zip(&plain) {
        assert_eq!(hit.id, original.id);
        assert!(hit.score > original.score, "{}", hit.id);
    }
}
