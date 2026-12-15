//! `razor_tag_refs`: the fork's `RazorExtractor.extractComponentTags` (Blazor `.razor` files only).

use std::sync::LazyLock;

use regex::bytes::Regex;

use ::source_model::js::js_regex;
use ::source_model::js::line_ranges;
use extract_base::sfc::markup_ref;
use super::{last_segment, BLAZOR_BUILTIN_COMPONENTS};
use ::shared_model::EdgeKind;
use ::shared_model::Language;
use ::shared_model::UnresolvedReference;

/// A PascalCase opening or self-closing tag on one line, with its attributes.
static TAG: LazyLock<Option<Regex>> = LazyLock::new(|| js_regex(r"<([A-Z][A-Za-z0-9_]*)\b([^>]*)>", ""));
/// A generic component's type argument: `TItem="CatalogItem"`.
static TYPE_ARG: LazyLock<Option<Regex>> = LazyLock::new(|| js_regex(r#"\bT[A-Za-z]*\s*=\s*"([A-Za-z_][\w.]*)""#, ""));

/// The `references` references from `component_id` for the component tags on each line of `view`: each
/// PascalCase tag that is not one of Blazor's own (column one past its `<`), then each capitalized type argument
/// it passes (column 0). HTML elements are lowercase and closing tags start `</`, so neither matches.
pub(crate) fn razor_tag_refs(view: &[u8], component_id: &str, file_path: &str) -> Vec<UnresolvedReference> {
    let (Some(tag), Some(type_arg)) = (TAG.as_ref(), TYPE_ARG.as_ref()) else { return Vec::new() };
    let mut out = Vec::new();
    let mut push = |name: &[u8], line: u32, column: usize| {
        let (name, column) = (String::from_utf8_lossy(name), u32::try_from(column).unwrap_or(u32::MAX));
        out.push(markup_ref(component_id, &name, EdgeKind::References, line, column, file_path, Language::Razor));
    };
    for (index, (start, end)) in line_ranges(view).into_iter().enumerate() {
        let line = u32::try_from(index + 1).unwrap_or(u32::MAX);
        for caps in tag.captures_iter(&view[start..end]) {
            let (Some(whole), Some(name), Some(attrs)) = (caps.get(0), caps.get(1), caps.get(2)) else { continue };
            if BLAZOR_BUILTIN_COMPONENTS.iter().any(|b| b.as_bytes() == name.as_bytes()) {
                continue;
            }
            push(name.as_bytes(), line, whole.start() + 1);
            for arg in type_arg.captures_iter(attrs.as_bytes()).filter_map(|c| c.get(1)) {
                let seg = last_segment(arg.as_bytes());
                if seg.first().is_some_and(u8::is_ascii_uppercase) {
                    push(seg, line, 0);
                }
            }
        }
    }
    out
}
