use super::Fts5CorpusStats;
use ::store::Store;
use ::store::StoreError;

pub fn view_corpus_stats(store: &Store) -> Result<Option<Fts5CorpusStats>, String> {
    match store.search_totals(&[]) {
        Ok(totals) => Ok(Some(Fts5CorpusStats::from(totals))),
        Err(StoreError::Unreadable { .. }) => Ok(None),
        Err(err) => Err(err.to_string()),
    }
}
