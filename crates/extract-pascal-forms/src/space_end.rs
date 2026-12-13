//! `space_end`: the end of the run of JavaScript `\s` units at an offset.

use ::source_files::js::is_js_space;

/// The offset just past the run of whitespace units (`is_js_space`) of the `js_view` `view` starting at `at`; `at`
/// itself when none starts there.
pub(crate) fn space_end(view: &[u8], at: usize) -> usize {
    let mut end = at;
    while end < view.len() && is_js_space(view[end]) {
        end += 1;
    }
    end
}
