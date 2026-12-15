//! `razor_directive_refs`: the fork's `RazorExtractor.extractDirectives`.

use std::sync::LazyLock;

use regex::bytes::Regex;

use ::source_model::js::js_regex;
use ::source_model::js::line_ranges;
use extract_base::sfc::markup_ref;
use super::{last_segment, type_names};
use ::shared_model::EdgeKind;
use ::shared_model::Language;
use ::shared_model::UnresolvedReference;

/// `@model Foo` / `@inherits Bar<Foo>`: the directive, then a type.
static MODEL: LazyLock<Option<Regex>> =
    LazyLock::new(|| js_regex(r"^\s*@(?:model|inherits)\s+([A-Za-z_][\w.]*(?:\s*<[^>]+>)?)", ""));
/// `@inject IService name`: the type, then the name.
static INJECT: LazyLock<Option<Regex>> =
    LazyLock::new(|| js_regex(r"^\s*@inject\s+([A-Za-z_][\w.]*(?:\s*<[^>]+>)?)\s+[A-Za-z_]", ""));
/// `@typeof(X)`, anywhere on a line.
static TYPEOF: LazyLock<Option<Regex>> = LazyLock::new(|| js_regex(r"@typeof\(\s*([A-Za-z_][\w.]*)\s*\)", ""));

/// The `references` references from `component_id` that the directives on each line of `view` make: every
/// `type_names` name of a `@model`, `@inherits` or `@inject` type (column 0), then each `@typeof(X)` whose last
/// segment is capitalized (at the `@`). Lines are 1-based.
pub(crate) fn razor_directive_refs(view: &[u8], component_id: &str, file_path: &str) -> Vec<UnresolvedReference> {
    let (Some(model), Some(inject), Some(type_of)) = (MODEL.as_ref(), INJECT.as_ref(), TYPEOF.as_ref()) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut push = |name: &str, line: u32, column: usize| {
        let column = u32::try_from(column).unwrap_or(u32::MAX);
        out.push(markup_ref(component_id, name, EdgeKind::References, line, column, file_path, Language::Razor));
    };
    for (index, (start, end)) in line_ranges(view).into_iter().enumerate() {
        let line = u32::try_from(index + 1).unwrap_or(u32::MAX);
        let text = &view[start..end];
        for re in [model, inject] {
            if let Some(ty) = re.captures(text).and_then(|caps| caps.get(1)) {
                type_names(ty.as_bytes()).iter().for_each(|name| push(name, line, 0));
            }
        }
        for caps in type_of.captures_iter(text) {
            let (Some(whole), Some(name)) = (caps.get(0), caps.get(1)) else { continue };
            let seg = last_segment(name.as_bytes());
            if seg.first().is_some_and(u8::is_ascii_uppercase) {
                push(&String::from_utf8_lossy(seg), line, whole.start());
            }
        }
    }
    out
}
