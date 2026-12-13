//! `Token`: what precedes an offset of the blanked Dart code.

/// The fork's `{ word, at }` answer of `tokenBefore` (`dart-local-scope.ts:423-431`): a word and the offset it starts
/// at; else the offset of the one character there (`word: null`); else the start of the code (`at: -1`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Token<'a> {
    Word(&'a [u8], usize),
    Char(usize),
    Start,
}
