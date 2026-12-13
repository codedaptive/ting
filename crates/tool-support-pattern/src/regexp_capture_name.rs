use crate::regexp_identifier::regexp_identifier;
use crate::regexp_parser::RegexpParser;

impl RegexpParser {
    /// Port of V8 `ParseCaptureGroupName` for grep-core.ts, with Unicode names in Annex B.
    pub(super) fn capture_name(&mut self) -> Result<String, &'static str> {
        let mut name = String::new();
        loop {
            let value = if self.current() == Some('\\') {
                self.position += 1;
                if self.current() != Some('u') {
                    return Err("Invalid capture group name");
                }
                self.position += 1;
                self.unicode_escape().ok_or("Invalid Unicode escape")?
            } else {
                self.name_codepoint().ok_or("Invalid capture group name")?
            };
            // V8 tests the decoded character, so an escaped '>' also ends a name.
            if value == u32::from('>') && !name.is_empty() {
                return Ok(name);
            }
            let c = char::from_u32(value).ok_or("Invalid capture group name")?;
            if !regexp_identifier(c, name.is_empty()) {
                return Err("Invalid capture group name");
            }
            name.push(c);
        }
    }

    fn name_codepoint(&mut self) -> Option<u32> {
        let lead = u32::from(*self.input.get(self.position)?);
        self.position += 1;
        if (0xd800..=0xdbff).contains(&lead) {
            if let Some(trail @ 0xdc00..=0xdfff) = self.input.get(self.position).copied().map(u32::from) {
                self.position += 1;
                return Some(0x10000 + ((lead - 0xd800) << 10) + trail - 0xdc00);
            }
        }
        Some(lead)
    }
}
