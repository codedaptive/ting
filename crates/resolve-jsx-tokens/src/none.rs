//! What the lexer reads past the text's end (4fdda779 jsx-code.ts:77, 164: `charCodeAt` past the end gives `NaN`).
//!
//! The lexer reads a file as a list of chars. JavaScript reads UTF-16 units; every class test is on ASCII or on
//! "any unit past 127", which a non-BMP char and both of its surrogate halves answer the same way, so a char stands
//! for one unit.

/// JavaScript's `NaN` past the end of the text: no class holds it.
pub(crate) const NONE: u32 = u32::MAX;
