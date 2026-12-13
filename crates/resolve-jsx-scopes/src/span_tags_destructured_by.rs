//! `SpanTags::destructured_by` (4fdda779 callback-synthesizer.ts:2345-2351).

use crate::destructures::destructures;
use crate::line_end::line_end;
use crate::span_tags::SpanTags;

impl SpanTags {
    /// Whether the span's code destructures `name` through its `index`th line (`destructures`), read once per line
    /// and name.
    pub fn destructured_by(&self, name: &str, index: usize) -> bool {
        let key = (index, name.to_string());
        if let Some(&binds) = self.destructured.borrow().get(&key) {
            return binds;
        }
        let binds = destructures(&self.src, name, line_end(&self.src, index));
        self.destructured.borrow_mut().insert(key, binds);
        binds
    }
}
