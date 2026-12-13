//! `phrase_column_instances`: how many times an FTS5 phrase occurs in each column of a row.

use ::fts_tokens::FtsToken;

/// Instances of `phrase` (its tokens, from `fts_tokens`) in each of `columns` (each column's tokens), as FTS5
/// counts them for bm25(): every position where the phrase's tokens follow one another inside one column, the last
/// token compared as a byte prefix when `prefix` is set (the fork's `"term"*`), the others exactly. Overlapping
/// instances all count (`"a a"` occurs twice in `a a a`). A phrase with no tokens occurs nowhere. Tokens are
/// compared whole: FTS5 cuts tokens past 32768 bytes when it indexes and queries (see `fts_tokens`), so two longer
/// tokens sharing their first 32768 bytes match there and not here.
pub fn phrase_column_instances(
    columns: &[Vec<FtsToken>],
    phrase: &[FtsToken],
    prefix: bool,
) -> Vec<u32> {
    columns
        .iter()
        .map(|column| {
            if phrase.is_empty() || column.len() < phrase.len() {
                return 0;
            }
            let last = phrase.len() - 1;
            let found = column.windows(phrase.len()).filter(|window| {
                window
                    .iter()
                    .zip(phrase)
                    .enumerate()
                    .all(|(i, (have, want))| {
                        if prefix && i == last {
                            have.text.as_bytes().starts_with(want.text.as_bytes())
                        } else {
                            have.text == want.text
                        }
                    })
            });
            found.count() as u32
        })
        .collect()
}
