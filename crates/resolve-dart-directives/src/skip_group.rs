//! `skip_group`: past a balanced bracket group of Dart source.

use crate::read_dart_string::read_dart_string;
use crate::skip_trivia::skip_trivia;

/// The byte index past the balanced `open` … `close` group at `i`, strings and comments skipped, or `None` when it
/// never closes (fork `skipGroup`, `dart-libraries.ts:153-168`).
pub(crate) fn skip_group(src: &str, mut i: usize, open: u8, close: u8) -> Option<usize> {
    let b = src.as_bytes();
    let mut depth = 0i32;
    while i < b.len() {
        i = skip_trivia(src, i);
        if let Some((_, end)) = read_dart_string(src, i) {
            i = end;
            continue;
        }
        match b.get(i) {
            Some(&c) if c == open => depth += 1,
            Some(&c) if c == close => {
                depth -= 1;
                if depth == 0 {
                    return Some(i + 1);
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}
