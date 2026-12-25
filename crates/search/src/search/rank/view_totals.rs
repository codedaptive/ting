use super::Fts5CorpusStats;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ViewTotals {
    Store,
    Read(Fts5CorpusStats),
    Unread,
}
