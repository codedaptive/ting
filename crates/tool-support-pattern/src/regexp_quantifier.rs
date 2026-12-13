use crate::regexp_parser::RegexpParser;

impl RegexpParser {
    /// Port of V8's `QuantifierPrefix` checks in grep-core.ts's pattern validation.
    pub(super) fn quantifier(&mut self) -> Result<bool, &'static str> {
        match self.current() {
            Some('*' | '+' | '?') => self.position += 1,
            Some('{') => {
                let Some((min, max)) = self.interval_quantifier() else {
                    return Ok(false);
                };
                if min > max {
                    return Err("numbers out of order in {} quantifier");
                }
            }
            _ => return Ok(false),
        }
        if self.current() == Some('?') {
            self.position += 1;
        }
        Ok(true)
    }
}
