//! `pascal_tag_refs`: the fork's Svelte and Astro `extractTemplateComponents`, which differ only in what they skip.

use std::sync::LazyLock;

use regex::bytes::Regex;

use ::source_model::js::js_regex;
use ::source_model::js::line_ranges;
use super::markup_ref;
use ::shared_model::EdgeKind;
use ::shared_model::Language;
use ::shared_model::UnresolvedReference;

static COMPONENT_TAG: LazyLock<Option<Regex>> = LazyLock::new(|| js_regex(r"<([A-Z][a-zA-Z0-9_$]*)\b", ""));

/// A `references` reference from `component_id` for every PascalCase opening or self-closing tag (`<Modal>`,
/// `<Button />`) on each line of `view` outside the `covered` lines, other than the names in `skip`: at the tag's
/// line, column one past its `<` in UTF-16 units. A closing tag starts `</` and a lowercase tag is HTML, so
/// neither matches.
pub fn pascal_tag_refs(
    view: &[u8],
    covered: &[(u32, u32)],
    skip: &[&str],
    component_id: &str,
    file_path: &str,
    language: Language,
) -> Vec<UnresolvedReference> {
    let Some(re) = COMPONENT_TAG.as_ref() else { return Vec::new() };
    let mut out = Vec::new();
    for (index, (start, end)) in line_ranges(view).into_iter().enumerate() {
        let line = u32::try_from(index).unwrap_or(u32::MAX);
        if covered.iter().any(|&(first, last)| line >= first && line <= last) {
            continue;
        }
        for caps in re.captures_iter(&view[start..end]) {
            let (Some(whole), Some(name)) = (caps.get(0), caps.get(1)) else { continue };
            let name = String::from_utf8_lossy(name.as_bytes());
            if skip.contains(&name.as_ref()) {
                continue;
            }
            let column = u32::try_from(whole.start() + 1).unwrap_or(u32::MAX);
            out.push(markup_ref(component_id, &name, EdgeKind::References, line + 1, column, file_path, language));
        }
    }
    out
}
