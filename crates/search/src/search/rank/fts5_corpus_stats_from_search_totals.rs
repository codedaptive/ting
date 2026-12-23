use super::Fts5CorpusStats;
use ::store::SearchTotals;

impl From<SearchTotals> for Fts5CorpusStats {
    fn from(totals: SearchTotals) -> Self {
        Self {
            rows: i64::try_from(totals.documents).unwrap_or(i64::MAX),
            tokens: i64::try_from(totals.tokens).unwrap_or(i64::MAX),
        }
    }
}
