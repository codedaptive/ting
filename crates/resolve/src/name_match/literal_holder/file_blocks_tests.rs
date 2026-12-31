// codechi:test zit
use super::file_blocks::file_blocks;

// fork name-matcher.ts:15923-15968: a file's `{…}` blocks read with comments and string contents blanked, so only code
// braces open a block; the index follows the file's text at its path.

/// Offsets: `{` at 4, a string's `{` at 7, a comment's `{` at 13, `}` at 18.
const SOURCE: &str = "f() { '{' /* { */ }";
/// Offsets: `{` at 7, `}` at 9.
const CHANGED: &str = "x; f() { }";

#[test]
fn file_blocks_reads_code_braces_and_follows_the_text() {
    // (text at `app.js`, offset, innermost block): the cold read, a repeat, the text changed at the same path, then
    // the first text again.
    let rows: [(&str, usize, Option<(usize, usize)>); 6] = [
        (SOURCE, 0, None),
        (SOURCE, 9, Some((4, 18))),
        (SOURCE, 14, Some((4, 18))),
        (CHANGED, 8, Some((7, 9))),
        (CHANGED, 5, None),
        (SOURCE, 5, Some((4, 18))),
    ];
    for (row, (text, offset, expected)) in rows.into_iter().enumerate() {
        assert_eq!(file_blocks("app.js", text).block_at(offset), expected, "row {row}");
    }
}
