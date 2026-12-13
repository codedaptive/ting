//! Price one real source line in UTF-16 units, with its trailing newline.
use crate::SourceView;
pub fn source_line_cost(view: &SourceView<'_>, line: u32) -> usize {
    if line == 0 || line > view.line_count() {
        return 0;
    }
    view.cost_prefix[line as usize] - view.cost_prefix[line as usize - 1]
}
