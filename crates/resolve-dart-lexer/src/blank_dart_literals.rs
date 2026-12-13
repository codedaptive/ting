//! `blank_dart_literals`: the source with its comments and string text blanked.

use crate::lexer::Lexer;

/// The source with comments and the text of string literals blanked to spaces, byte by byte, offsets and newlines
/// (`\n`, `\r`) kept (fork `blankDartLiterals`, `dart-local-scope.ts:534-630`). Code inside a `${…}` interpolation
/// stays, minus the braces that delimit it; block comments nest; raw strings (`r'…'`) have no escapes or
/// interpolation; a string with one quote character (not a triple) ends at its line's end however it was left. The
/// fork counts in UTF-16 units and keeps non-ASCII text outside literals; here a non-ASCII blank outside them (a
/// byte-order mark) is blanked to spaces too, so the byte-wise ASCII `\s` of the readers after this sees what the
/// fork's Unicode `\s` sees. Dart identifiers are ASCII, so every other non-ASCII byte is in a literal or a comment.
pub fn blank_dart_literals(source: &str) -> Vec<u8> {
    let mut lexer = Lexer { source, out: source.as_bytes().to_vec(), quote: None, raw: false, suspended: Vec::new() };
    let mut i = 0;
    while i < source.len() {
        i = match lexer.quote {
            Some(quote) => lexer.in_string(i, quote),
            None => lexer.in_code(i),
        };
    }
    lexer.out
}
