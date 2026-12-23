use ::search::search::rank::Fts5CorpusStats;
use ::store::Store;
use ::store::StoreError;

pub(crate) fn view_totals(view: &Store) -> Result<Option<Fts5CorpusStats>, StoreError> {
    match view.search_totals(&[]) {
        Ok(totals) => Ok(Some(Fts5CorpusStats::from(totals))),
        Err(StoreError::Unreadable { .. }) => Ok(None),
        Err(err) => Err(err),
    }
}
