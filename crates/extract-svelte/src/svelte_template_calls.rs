//! `svelte_template_calls`: the fork's `SvelteExtractor.extractTemplateCalls`.

use std::sync::LazyLock;

use regex::bytes::Regex;

use ::source_model::js::js_regex;
use ::source_model::js::line_ranges;
use extract_base::sfc::{expression_calls, markup_ref};
use super::SVELTE_RUNES;
use ::shared_model::EdgeKind;
use ::shared_model::Language;
use ::shared_model::UnresolvedReference;

/// A `{…}` expression on one line, not a block tag (`{#if}`, `{:else}`, `{/if}`, `{@html}`).
static EXPR: LazyLock<Option<Regex>> = LazyLock::new(|| js_regex(r"\{([^}#/:@][^}]*)\}", ""));

/// Control-flow words the call scan can read as callees.
const NOT_CALLS: [&str; 4] = ["if", "else", "each", "await"];

/// A `calls` reference from `component_id` for every call in a `{…}` expression on each line of `view` outside
/// the `covered` lines, other than runes and control-flow words: at the line, and at the column the fork gives,
/// the offset of the expression's `{` plus the call's offset inside the expression (one before the callee).
pub(crate) fn svelte_template_calls(
    view: &[u8],
    covered: &[(u32, u32)],
    component_id: &str,
    file_path: &str,
) -> Vec<UnresolvedReference> {
    let Some(re) = EXPR.as_ref() else { return Vec::new() };
    let mut out = Vec::new();
    for (index, (start, end)) in line_ranges(view).into_iter().enumerate() {
        let line = u32::try_from(index).unwrap_or(u32::MAX);
        if covered.iter().any(|&(first, last)| line >= first && line <= last) {
            continue;
        }
        for caps in re.captures_iter(&view[start..end]) {
            let (Some(whole), Some(expr)) = (caps.get(0), caps.get(1)) else { continue };
            for (name, at) in expression_calls(expr.as_bytes()) {
                if SVELTE_RUNES.contains(&name.as_str()) || NOT_CALLS.contains(&name.as_str()) {
                    continue;
                }
                let column = u32::try_from(whole.start() + at).unwrap_or(u32::MAX);
                let line_no = line + 1;
                out.push(markup_ref(component_id, &name, EdgeKind::Calls, line_no, column, file_path, Language::Svelte));
            }
        }
    }
    out
}
