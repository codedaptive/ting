// codechi:test zit
use super::rank_fixture::node;
use super::{view_corpus_stats, Fts5CorpusStats};
use ::shared::test_support::TempDir;
use ::store::location::DATABASE_FILENAME;
use ::store::{Store, StoreBatch};

mod integration {
    use super::*;

    #[test]
    fn zit_pending_counts_give_no_totals_until_filled() {
        let dir = TempDir::new("view-corpus-stats");
        let store = Store::open_writer(&dir.join(DATABASE_FILENAME)).unwrap();
        store
            .write_batch(&StoreBatch {
                nodes: &[node("n1", "alpha", "a.rs"), node("n2", "beta", "a.rs")],
                ..Default::default()
            })
            .unwrap();
        assert_eq!(view_corpus_stats(&store), Ok(None), "pending");
        store.fill_search_counts().unwrap();
        assert_eq!(
            view_corpus_stats(&store),
            Ok(Some(Fts5CorpusStats { rows: 2, tokens: 10 })),
            "filled"
        );
    }
}
