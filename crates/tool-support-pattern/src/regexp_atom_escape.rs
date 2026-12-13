use crate::regexp_parser::RegexpParser;

impl RegexpParser {
    /// Port of V8 `AtomEscape` for grep-core.ts; returns true for boundary assertions.
    pub(super) fn atom_escape(&mut self) -> Result<bool, &'static str> {
        self.position += 1;
        match self.current() {
            None => return Err("\\ at end of pattern"),
            Some('b' | 'B') => {
                self.position += 1;
                return Ok(true);
            }
            Some('k') if self.has_names => {
                self.position += 1;
                if self.current() != Some('<') {
                    return Err("Invalid named reference");
                }
                self.position += 1;
                let name = self.capture_name()?;
                self.references.push(name);
            }
            Some('1'..='9') => {
                let start = self.position;
                let mut index = 0;
                while let Some(c @ '0'..='9') = self.current() {
                    index = index * 10 + u32::from(c) - u32::from('0');
                    if index > 32767 {
                        break;
                    }
                    self.position += 1;
                }
                if index > 32767 || usize::try_from(index).is_ok_and(|i| i > self.total_captures) {
                    self.position = start;
                    self.character_escape(false)?;
                }
            }
            Some('d' | 'D' | 's' | 'S' | 'w' | 'W') => self.position += 1,
            _ => {
                self.character_escape(false)?;
            }
        }
        Ok(false)
    }
}
