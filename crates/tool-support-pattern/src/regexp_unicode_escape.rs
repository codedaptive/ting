use crate::regexp_parser::RegexpParser;

impl RegexpParser {
    /// Port of V8 `ParseUnicodeEscape` in forced-Unicode capture names for grep-core.ts.
    pub(super) fn unicode_escape(&mut self) -> Option<u32> {
        if self.current() == Some('{') {
            self.position += 1;
            let mut n = 0u32;
            let mut digits = 0;
            while let Some(c) = self.current().and_then(|c| c.to_digit(16)) {
                n = n.checked_mul(16)?.checked_add(c)?;
                if n > 0x10ffff {
                    return None;
                }
                self.position += 1;
                digits += 1;
            }
            if digits == 0 || self.current() != Some('}') {
                return None;
            }
            self.position += 1;
            return Some(n);
        }
        let lead = self.hex_escape(4)?;
        if (0xd800..=0xdbff).contains(&lead)
            && self.input.get(self.position..self.position + 2) == Some(&[0x5c, 0x75])
        {
            let start = self.position;
            self.position += 2;
            if let Some(trail @ 0xdc00..=0xdfff) = self.hex_escape(4) {
                return Some(0x10000 + ((lead - 0xd800) << 10) + trail - 0xdc00);
            }
            self.position = start;
        }
        Some(lead)
    }
}
