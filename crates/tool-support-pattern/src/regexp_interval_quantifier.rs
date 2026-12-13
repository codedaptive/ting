use crate::regexp_parser::RegexpParser;

impl RegexpParser {
    /// Port of V8 `ParseIntervalQuantifier`, including its saturated bounds and rewind.
    pub(super) fn interval_quantifier(&mut self) -> Option<(u32, u32)> {
        let start = self.position;
        self.position += 1;
        let bounds = (|| {
            if !self.current().is_some_and(|c| c.is_ascii_digit()) {
                return None;
            }
            let min = self.decimal();
            if self.current() == Some('}') {
                self.position += 1;
                return Some((min, min));
            }
            if self.current() != Some(',') {
                return None;
            }
            self.position += 1;
            // V8's infinity is the maximum signed 32-bit integer.
            let max = if self.current() == Some('}') { 2147483647 } else { self.decimal() };
            if self.current() != Some('}') {
                return None;
            }
            self.position += 1;
            Some((min, max))
        })();
        if bounds.is_none() {
            self.position = start;
        }
        bounds
    }
}

impl RegexpParser {
    fn decimal(&mut self) -> u32 {
        let mut n: u32 = 0;
        while let Some(c @ '0'..='9') = self.current() {
            n = n.saturating_mul(10).saturating_add(u32::from(c) - u32::from('0')).min(2147483647);
            self.position += 1;
        }
        n
    }
}
