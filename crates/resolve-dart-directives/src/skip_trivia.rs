//! `skip_trivia`: past the whitespace and comments of Dart source.

/// The UTF-8 byte-order mark.
const BOM: &[u8] = "\u{feff}".as_bytes();

/// The byte index past the whitespace and comments at `i` (fork `skipTrivia`, `dart-libraries.ts:82-110`): spaces,
/// tab to carriage return, the byte-order mark, a `//` comment to its line's end, and `/* */`, which nests in Dart.
pub fn skip_trivia(src: &str, mut i: usize) -> usize {
    let b = src.as_bytes();
    while i < b.len() {
        if b[i] == b' ' || (9..=13).contains(&b[i]) {
            i += 1;
        } else if b[i..].starts_with(BOM) {
            i += BOM.len();
        } else if b[i..].starts_with(b"//") {
            i = src[i + 2..].find('\n').map_or(b.len(), |newline| i + 2 + newline + 1);
        } else if b[i..].starts_with(b"/*") {
            i = past_block_comment(b, i + 2);
        } else {
            break;
        }
    }
    i
}

/// The index past the `*/` closing a block comment whose body starts at `i`, nested comments included; the end of
/// the source when it never closes.
fn past_block_comment(b: &[u8], mut i: usize) -> usize {
    let mut depth = 1;
    while i < b.len() && depth > 0 {
        if b[i..].starts_with(b"/*") {
            depth += 1;
            i += 2;
        } else if b[i..].starts_with(b"*/") {
            depth -= 1;
            i += 2;
        } else {
            i += 1;
        }
    }
    i
}
