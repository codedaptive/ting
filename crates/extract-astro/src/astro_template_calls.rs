//! `astro_template_calls`: the fork's `AstroExtractor.extractTemplateCalls`.

use std::sync::LazyLock;

use regex::bytes::Regex;

use ::source_model::js::js_regex;
use ::source_model::js::line_ranges;
use extract_base::sfc::{expression_calls, markup_ref};
use ::shared_model::EdgeKind;
use ::shared_model::Language;
use ::shared_model::UnresolvedReference;

/// A complete `{…}` group on one line, not a JSX comment (`{/* … */}`).
static EXPR: LazyLock<Option<Regex>> = LazyLock::new(|| js_regex(r"\{([^}/][^}]*)\}", ""));
/// A group opened and not closed on its line (`{posts.map((post) => (`).
static OPEN_EXPR: LazyLock<Option<Regex>> = LazyLock::new(|| js_regex(r"\{([^}/][^}]*)$", ""));

/// Words valid before `(` in an expression that are not calls.
const NOT_CALLS: [&str; 3] = ["if", "await", "function"];

/// A `calls` reference from `component_id` for every call in the template expressions on each line of `view`
/// outside the `covered` lines: in each complete `{…}` group, and in a group left open at the end of the line
/// (looked for once the complete groups are removed, and placed at the line's last `{`). The column is the
/// group's `{` plus the call's offset inside the group's text, as the fork computes it.
pub(crate) fn astro_template_calls(
    view: &[u8],
    covered: &[(u32, u32)],
    component_id: &str,
    file_path: &str,
) -> Vec<UnresolvedReference> {
    let (Some(expr_re), Some(open_re)) = (EXPR.as_ref(), OPEN_EXPR.as_ref()) else { return Vec::new() };
    let mut out = Vec::new();
    for (index, (start, end)) in line_ranges(view).into_iter().enumerate() {
        let line_no = u32::try_from(index).unwrap_or(u32::MAX);
        if covered.iter().any(|&(first, last)| line_no >= first && line_no <= last) {
            continue;
        }
        let line = &view[start..end];
        let mut exprs: Vec<(Vec<u8>, usize)> = expr_re
            .captures_iter(line)
            .filter_map(|caps| Some((caps.get(1)?.as_bytes().to_vec(), caps.get(0)?.start())))
            .collect();
        let rest = expr_re.replace_all(line, &b""[..]);
        if let Some(text) = open_re.captures(&rest).and_then(|caps| caps.get(1)) {
            let brace = line.iter().rposition(|&b| b == b'{').unwrap_or(0);
            exprs.push((text.as_bytes().to_vec(), brace));
        }
        for (text, offset) in exprs {
            for (name, at) in expression_calls(&text) {
                if NOT_CALLS.contains(&name.as_str()) {
                    continue;
                }
                let column = u32::try_from(offset + at).unwrap_or(u32::MAX);
                let line = line_no + 1;
                out.push(markup_ref(component_id, &name, EdgeKind::Calls, line, column, file_path, Language::Astro));
            }
        }
    }
    out
}
