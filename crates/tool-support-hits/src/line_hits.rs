use crate::{hit_text, match_column, RawHit};
use regex::bytes::Regex;

/// One hit per line of `text` that `regex` matches, as ripgrep reports them: lines end at each
/// `\n` (a `\r` stays in the line), the match runs on the line without its `\n`, and the column
/// is the first match's. Lines past `u32::MAX` are not searched.
pub fn line_hits(path: &str, text: &[u8], regex: &Regex, mut on_hit: impl FnMut(RawHit)) {
    for (number, line) in (1..=u32::MAX).zip(text.split_inclusive(|byte| *byte == b'\n')) {
        let Some(found) = regex.find(line.strip_suffix(b"\n").unwrap_or(line)) else {
            continue;
        };
        let (text, cut_surrogate) = hit_text(line);
        on_hit(RawHit {
            path: path.to_owned(),
            line: number,
            text,
            cut_surrogate,
            column: u32::try_from(match_column(line, found.start())).ok(),
        });
    }
}
