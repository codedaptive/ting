//! `skip_annotation`: past a Dart metadata annotation.

use crate::identifier_at::identifier_at;
use crate::skip_group::skip_group;
use crate::skip_trivia::skip_trivia;

/// The byte index past the metadata annotation whose `@` is at `i` — `@TestOn('vm')`, `@Tags(['slow'])`, `@JS()`,
/// `@a.b<T>(…)` — (fork `skipAnnotation`, `dart-libraries.ts:171-194`): its dotted name, then type arguments and
/// arguments when present. A group that never closes runs to the end of the source.
pub fn skip_annotation(src: &str, mut i: usize) -> usize {
    let b = src.as_bytes();
    i += 1;
    loop {
        i = skip_trivia(src, i);
        let Some(name) = identifier_at(src, i) else {
            return i;
        };
        i += name.len();
        let next = skip_trivia(src, i);
        if b.get(next) != Some(&b'.') {
            break;
        }
        i = next + 1;
    }
    i = skip_trivia(src, i);
    if b.get(i) == Some(&b'<') {
        let Some(end) = skip_group(src, i, b'<', b'>') else {
            return b.len();
        };
        i = skip_trivia(src, end);
    }
    if b.get(i) == Some(&b'(') {
        return skip_group(src, i, b'(', b')').unwrap_or(b.len());
    }
    i
}
