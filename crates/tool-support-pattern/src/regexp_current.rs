use crate::regexp_parser::RegexpParser;

impl RegexpParser {
    /// V8 `current` for grep-core.ts's pattern check; surrogate units are not syntax.
    pub(super) fn current(&self) -> Option<char> {
        self.input.get(self.position).map(|unit| char::from_u32(u32::from(*unit)).unwrap_or('\u{fffd}'))
    }
}
