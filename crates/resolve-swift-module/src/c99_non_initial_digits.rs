//! `C99_NON_INITIAL_DIGITS`: the digits that may not start a c99name (ASCII 0-9 and the Annex D digit ranges).
//!
//! Same source and commit as `C99_ALLOWED_RANGES` (its "Apply further restrictions to the prefix" step); every range
//! here is also in that table.

/// Inclusive `[first, last]` code-point ranges, flattened as `first, last, first, last, ...`.
pub(crate) const C99_NON_INITIAL_DIGITS: [u32; 30] = [
    0x0030, 0x0039, 0x0660, 0x0669, 0x06f0, 0x06f9, 0x0966, 0x096f, 0x09e6, 0x09ef, 0x0a66, 0x0a6f,
    0x0ae6, 0x0aef, 0x0b66, 0x0b6f, 0x0be7, 0x0bef, 0x0c66, 0x0c6f, 0x0ce6, 0x0cef, 0x0d66, 0x0d6f,
    0x0e50, 0x0e59, 0x0ed0, 0x0ed9, 0x0f20, 0x0f33,
];
