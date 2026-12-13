use crate::regexp_parser::RegexpParser;

impl RegexpParser {
    /// Port of V8 `ParseCharacterClass` and `ParseClassRanges` for grep-core.ts.
    pub(super) fn character_class(&mut self) -> Result<(), &'static str> {
        self.position += 1;
        if self.current() == Some('^') {
            self.position += 1;
        }
        while self.current().is_some() && self.current() != Some(']') {
            let first = self.class_atom()?;
            if self.current() != Some('-') {
                continue;
            }
            self.position += 1;
            if matches!(self.current(), None | Some(']')) {
                break;
            }
            let second = self.class_atom()?;
            // Annex B permits class escapes at either end, treating '-' literally.
            if matches!((first, second), (Some(a), Some(b)) if a > b) {
                return Err("Range out of order in character class");
            }
        }
        if self.current() != Some(']') {
            return Err("Unterminated character class");
        }
        self.position += 1;
        Ok(())
    }

    fn class_atom(&mut self) -> Result<Option<u32>, &'static str> {
        if self.current() != Some('\\') {
            let value = u32::from(self.input[self.position]);
            self.position += 1;
            return Ok(Some(value));
        }
        self.position += 1;
        if matches!(self.current(), Some('d' | 'D' | 's' | 'S' | 'w' | 'W')) {
            self.position += 1;
            return Ok(None);
        }
        self.character_escape(true).map(Some)
    }
}
