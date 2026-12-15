//! `vue_tag_refs`: the fork's `VueExtractor.extractTemplateComponents`.

use std::sync::LazyLock;

use regex::bytes::Regex;

use ::source_model::js::js_regex;
use ::source_model::js::line_ranges;
use extract_base::sfc::{covered_lines, markup_ref};
use super::kebab_to_pascal;
use ::shared_model::EdgeKind;
use ::shared_model::Language;
use ::shared_model::UnresolvedReference;

static TAG: LazyLock<Option<Regex>> = LazyLock::new(|| js_regex(r"<([A-Za-z][A-Za-z0-9_-]*)\b", ""));

/// Vue's own components, checked after the kebab-case conversion, so `<keep-alive>` is caught too.
const VUE_BUILTIN_COMPONENTS: [&str; 7] =
    ["Transition", "TransitionGroup", "KeepAlive", "Suspense", "Teleport", "Component", "Slot"];

/// A `references` reference from `component_id` for each component tag on lines of `view` outside `<script>` and
/// `<style>` elements with a body; self-closing elements' attributes are markup. PascalCase tags stay as written,
/// kebab-case ones (`<my-button>`) use `kebab_to_pascal`, excluding Vue's own; at the line, column one past `<`.
/// A lowercase tag without a hyphen is an HTML element.
pub(crate) fn vue_tag_refs(view: &[u8], component_id: &str, file_path: &str) -> Vec<UnresolvedReference> {
    let Some(re) = TAG.as_ref() else { return Vec::new() };
    let covered = covered_lines(view);
    let mut out = Vec::new();
    for (index, (start, end)) in line_ranges(view).into_iter().enumerate() {
        let line = u32::try_from(index).unwrap_or(u32::MAX);
        if covered.iter().any(|&(first, last)| line >= first && line <= last) {
            continue;
        }
        for caps in re.captures_iter(&view[start..end]) {
            let (Some(whole), Some(raw)) = (caps.get(0), caps.get(1)) else { continue };
            let raw = String::from_utf8_lossy(raw.as_bytes());
            let name = if raw.starts_with(|c: char| c.is_ascii_uppercase()) {
                raw.into_owned()
            } else if raw.contains('-') {
                kebab_to_pascal(&raw)
            } else {
                continue;
            };
            if VUE_BUILTIN_COMPONENTS.contains(&name.as_str()) {
                continue;
            }
            let column = u32::try_from(whole.start() + 1).unwrap_or(u32::MAX);
            out.push(markup_ref(component_id, &name, EdgeKind::References, line + 1, column, file_path, Language::Vue));
        }
    }
    out
}
