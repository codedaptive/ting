use crate::regexp_parser::RegexpParser;

impl RegexpParser {
    /// Port of V8 `ParseHexEscape` for grep-core.ts, rewinding malformed escapes.
    pub(super) fn hex_escape(&mut self, length: usize) -> Option<u32> {
        let mut n = 0;
        for offset in 0..length {
            n = n * 16 + char::from_u32(u32::from(*self.input.get(self.position + offset)?))?.to_digit(16)?;
        }
        self.position += length;
        Some(n)
    }
}
