//! Build a prefix-price table that includes Read-style numbering and each newline.
use crate::SourceView;
use search::search::js_length;
impl<'a> SourceView<'a> {
    pub fn new(content: &'a str, numbered: bool) -> Self {
        let lines = content.split('\n').collect::<Vec<_>>();
        let mut cost_prefix = vec![0usize];
        for (i, line) in lines.iter().enumerate() {
            let cost = js_length(line) + 1 + if numbered { (i + 1).to_string().len() + 1 } else { 0 };
            let prior = cost_prefix.last().copied().unwrap_or(0);
            cost_prefix.push(prior.saturating_add(cost));
        }
        Self { lines, numbered, cost_prefix }
    }
}
