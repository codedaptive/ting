use crate::regexp_group::RegexpGroup;
use crate::regexp_parser::RegexpParser;

impl RegexpParser {
    /// Port of V8 `ParseOpenParenthesis` for grep-core.ts's pattern check.
    pub(super) fn open_group(&mut self) -> Result<(), &'static str> {
        self.position += 1;
        let mut capturing = true;
        let mut named = false;
        let mut lookbehind = false;
        if self.current() == Some('?') {
            self.position += 1;
            match self.current() {
                Some(':') => {
                    capturing = false;
                    self.position += 1;
                }
                Some('=' | '!') => {
                    capturing = false;
                    self.position += 1;
                }
                Some('<') => {
                    self.position += 1;
                    if matches!(self.current(), Some('=' | '!')) {
                        capturing = false;
                        lookbehind = true;
                        self.position += 1;
                    } else {
                        named = true;
                    }
                }
                Some('i' | 'm' | 's' | '-') => {
                    self.modifiers()?;
                    capturing = false;
                }
                _ => return Err("Invalid group"),
            }
        }
        if capturing {
            // V8 has 65536 registers, two per capture plus the whole match.
            if self.captures == 32767 {
                return Err("Too many captures");
            }
            self.captures += 1;
        }
        let name = if named { Some(self.capture_name()?) } else { None };
        self.groups.push(RegexpGroup {
            name,
            capture_index: self.captures,
            lookbehind,
            excluded: self.groups[self.groups.len() - 1].excluded.clone(),
        });
        Ok(())
    }
}

impl RegexpParser {
    fn modifiers(&mut self) -> Result<(), &'static str> {
        let mut flags = Vec::new();
        let mut dash = false;
        loop {
            match self.current() {
                Some('-') => {
                    if dash {
                        return Err("Multiple dashes in flag group");
                    }
                    dash = true;
                }
                Some(c @ ('i' | 'm' | 's')) => {
                    if flags.contains(&c) {
                        return Err("Repeated flag in flag group");
                    }
                    flags.push(c);
                }
                Some(':') => {
                    if dash && flags.is_empty() {
                        return Err("Invalid flag group");
                    }
                    self.position += 1;
                    return Ok(());
                }
                _ => return Err("Invalid group"),
            }
            self.position += 1;
        }
    }
}
