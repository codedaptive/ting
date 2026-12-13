use crate::regexp_parser::RegexpParser;

impl RegexpParser {
    /// Port of V8 `ParseCharacterEscape` for grep-core.ts's Annex B pattern check.
    pub(super) fn character_escape(&mut self, in_class: bool) -> Result<u32, &'static str> {
        let Some(c) = self.current() else {
            return Err("\\ at end of pattern");
        };
        match c {
            'c' => {
                if let Some(next) = self.input.get(self.position + 1).copied() {
                    if matches!(next, 65..=90 | 97..=122) || (in_class && matches!(next, 48..=57 | 95)) {
                        self.position += 2;
                        return Ok(u32::from(next & 31));
                    }
                }
                // Annex B leaves 'c' unconsumed and treats the backslash literally.
                return Ok(u32::from('\\'));
            }
            '0'..='7' => {
                let mut n = u32::from(c) - u32::from('0');
                self.position += 1;
                if let Some(d @ '0'..='7') = self.current() {
                    n = n * 8 + u32::from(d) - u32::from('0');
                    self.position += 1;
                    if n < 32 {
                        if let Some(e @ '0'..='7') = self.current() {
                            n = n * 8 + u32::from(e) - u32::from('0');
                            self.position += 1;
                        }
                    }
                }
                return Ok(n);
            }
            'u' | 'x' => {
                self.position += 1;
                return Ok(self.hex_escape(if c == 'u' { 4 } else { 2 }).unwrap_or(u32::from(c)));
            }
            'k' if self.has_names => return Err("Invalid escape"),
            _ => {}
        }
        let value = match c {
            'f' => 12,
            'n' => 10,
            'r' => 13,
            't' => 9,
            'v' => 11,
            'b' if in_class => 8,
            _ => u32::from(self.input[self.position]),
        };
        self.position += 1;
        Ok(value)
    }
}
