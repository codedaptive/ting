// codechi:test rit

use super::candidate::Candidate;
use super::candidate_filters::CandidateFilters;
use super::fts_candidate_page::fts_candidate_page;
use super::node_catalog::NodeCatalog;
use super::Fts5CorpusStats;
use super::ViewTotals;
use super::rank_fixture::{ids, node, RankIndex};
use ::shared::Node;

const CORPUS: Fts5CorpusStats = Fts5CorpusStats { rows: 4, tokens: 20 };

fn page_of(
    index: &mut RankIndex,
    layer_ids: &[String],
    corpus: Fts5CorpusStats,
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
        ViewTotals::Read(corpus),
        &filters,
        take,
        offset,
    )
}

fn page(index: &mut RankIndex, take: usize, offset: usize) -> Vec<Candidate> {
    page_of(index, &[], CORPUS, || Some(take), offset).unwrap()
}

fn nodes() -> [Node; 4] {
    [
        node("1", "alpha", "a.rs"),
        node("2", "alphaB", "a.rs"),
        node("3", "alphaC", "a.rs"),
        node("4", "other", "a.rs"),
    ]
}

mod integration {
    use super::*;

    #[test]
    fn rit_no_page_size_gives_no_candidates_and_keeps_the_reader_usable() {
        let mut index = RankIndex::new("fts-page-none", &nodes(), true);
        assert_eq!(page_of(&mut index, &[], CORPUS, || None, 0), Ok(vec![]));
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

        let nodes: Vec<Node> = (1..=4)
            .map(|i| Node {
                start_line: i,
                ..node(&format!("n{}", 5 - i), "alpha", "same.rs")
            })
            .collect();
        for reversed in [false, true] {
            let mut rows = nodes.clone();
            if reversed {
                rows.reverse();
            }
            let mut index = RankIndex::new("fts-page-tied-key", &rows, true);
            assert_eq!(ids(&page(&mut index, 2, 1), |c| &c.id), ["n3", "n2"], "reversed {reversed}");
        }
    }

    #[test]
    fn rit_larger_corpus_totals_raise_each_score_for_the_same_hits() {
        let mut index = RankIndex::new("fts-page-totals", &nodes(), true);
        let plain = page(&mut index, 3, 0);
        assert_eq!(plain.len(), 3);
        let larger = Fts5CorpusStats { rows: 400, tokens: 2000 };
        let merged = page_of(&mut index, &[], larger, || Some(3), 0).unwrap();
        assert_eq!(merged.len(), plain.len());
        for (hit, original) in merged.iter().zip(&plain) {
            assert_eq!(hit.id, original.id);
            assert!(hit.score > original.score, "{}", hit.id);
        }
    }
}
