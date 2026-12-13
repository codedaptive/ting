use crate::regexp_parser::RegexpParser;

impl RegexpParser {
    /// Port of V8 `ParseDisjunction` and `PatchNamedBackReferences` for grep-core.ts.
    pub(super) fn parse(&mut self) -> Result<(), &'static str> {
        while let Some(c) = self.current() {
            let lookbehind = match c {
                '(' => {
                    self.open_group()?;
                    continue;
                }
                ')' => self.close_group()?,
                '|' => {
                    let index = self.groups.len() - 1;
                    if self.captures > self.groups[index].capture_index {
                        let start = self.groups[index].capture_index + 1;
                        self.groups[index].excluded.push((start, self.captures));
                    }
                    self.position += 1;
                    continue;
                }
                '*' | '+' | '?' => return Err("Nothing to repeat"),
                '^' | '$' => {
                    self.position += 1;
                    continue;
                }
                '[' => {
                    self.character_class()?;
                    false
                }
                '\\' => {
                    if self.atom_escape()? {
                        continue;
                    }
                    false
                }
                '{' => {
                    if self.interval_quantifier().is_some() {
                        return Err("Nothing to repeat");
                    }
                    self.position += 1;
                    false
                }
                _ => {
                    self.position += 1;
                    false
                }
            };
            if self.quantifier()? && lookbehind {
                return Err("Invalid quantifier");
            }
        }
        if self.groups.len() > 1 {
            return Err("Unterminated group");
        }
        if self.references.iter().any(|name| !self.names.contains_key(name)) {
            return Err("Invalid named capture referenced");
        }
        Ok(())
    }
}
