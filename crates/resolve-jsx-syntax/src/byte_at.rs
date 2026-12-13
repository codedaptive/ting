//! `byte_at`: the fork's `code[i]` for the byte-level code walks (4fdda779 callback-synthesizer.ts:2518-2553). Every
//! bracket, quote and identifier char they compare is ASCII, so a byte answers what the fork's char does.

/// The byte at `at`; `None` past either end.
pub fn byte_at(code: &str, at: isize) -> Option<u8> {
    usize::try_from(at)
        .ok()
        .and_then(|i| code.as_bytes().get(i).copied())
}
