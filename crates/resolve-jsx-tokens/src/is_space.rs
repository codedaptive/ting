//! Whether a char is white space to the lexer (4fdda779 jsx-code.ts:58-59).

pub fn is_space(c: u32) -> bool {
    matches!(c, 32 | 10 | 13 | 9 | 11 | 12 | 0xa0 | 0xfeff)
}
