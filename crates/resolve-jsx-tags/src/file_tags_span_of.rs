//! `FileTags::span_of`: the tags a parent's span holds, once per span (4fdda779 callback-synthesizer.ts:2702-2723).

use std::rc::Rc;

use ::shared_model::Node;

use crate::file_tags::FileTags;
use resolve_jsx_scopes::SpanTags;

impl FileTags<'_> {
    /// The tags of `func`'s lines. Functions that span the same lines share them (every function of a minified
    /// bundle spans its one line), so a span is read once. A parent that owns its lines (#2587) reads only those,
    /// the rest left blank, under its own key.
    pub fn span_of(&self, func: &Node) -> Rc<SpanTags> {
        let owner = self.owners.owns(&func.id, 0).is_some();
        let key = if owner { func.id.clone() } else { format!("{}:{}", func.start_line, func.end_line) };
        if let Some(names) = self.spans.borrow().get(&key) {
            return Rc::clone(names);
        }
        let index = |line: u32| usize::try_from(line).unwrap_or(usize::MAX);
        let end = index(func.end_line).min(self.lines.len());
        let start = index(func.start_line).saturating_sub(1).min(end);
        let text: Vec<&str> = (func.start_line..)
            .zip(&self.lines[start..end])
            .map(|(line, &text)| {
                let kept = !owner || self.owners.owns(&func.id, line) == Some(true);
                if kept { text } else { "" }
            })
            .collect();
        let names = Rc::new(SpanTags::new(text.join("\n"), func.start_line));
        self.spans.borrow_mut().insert(key, Rc::clone(&names));
        names
    }
}
