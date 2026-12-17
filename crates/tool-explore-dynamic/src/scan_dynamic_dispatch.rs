//! Bounded query-time scanner; shapes match blanked text, keys and snippets use original bytes.
use crate::{
    boundary_comment_lang, boundary_snippet, derive_boundary_key, is_runtime_import_argument, record_boundary,
    scan_python_getattr, BoundaryMatch, BOUNDARY_FORMS, MAX_MATCHES_PER_BODY,
};
use regex::Regex;
use strip_comments_strings::blank_string_contents;
use strip_comments_languages::strip_comments_for_regex;
pub fn scan_dynamic_dispatch(
    body: &str,
    language: &str,
    file_start_line: u32,
) -> Result<Vec<BoundaryMatch>, regex::Error> {
    // A 60,000-UTF-16-unit prefix bounds regex work on large bodies; sites beyond that prefix are not scanned.
    let original = ::shared_text::utf16_prefix(body, 60000);
    let comments = boundary_comment_lang(language).map(|lang| strip_comments_for_regex(original, lang));
    let stripped = blank_string_contents(comments.as_deref().unwrap_or(original), None);
    let mut out = Vec::new();
    if language == "python" {
        scan_python_getattr(&stripped, original, file_start_line, &mut out)?;
    }
    for spec in BOUNDARY_FORMS {
        if out.len() >= MAX_MATCHES_PER_BODY {
            break;
        }
        if !spec.languages.is_empty() && !spec.languages.contains(&language) {
            continue;
        }
        let pattern = Regex::new(spec.pattern)?;
        for m in pattern.find_iter(&stripped) {
            if spec.form == "dynamic-import"
                && spec.languages.contains(&"typescript")
                && !is_runtime_import_argument(&stripped, original, m.end())
            {
                continue;
            }
            let extra = ::shared_text::utf16_prefix(&original[m.end()..], spec.key_window);
            let extra = extra.split('\n').next().unwrap_or("");
            let slice = &original[m.start()..m.end() + extra.len()];
            let derived = derive_boundary_key(spec.form, slice)?;
            let (key, key_is_type) =
                derived.map_or((None, None), |(key, typed)| (Some(key), typed.then_some(true)));
            record_boundary(
                &mut out,
                BoundaryMatch {
                    form: spec.form.into(),
                    label: spec.label.into(),
                    snippet: boundary_snippet(original, m.start()),
                    line: file_start_line
                        .saturating_add(original[..m.start()].bytes().filter(|&b| b == b'\n').count() as u32),
                    key,
                    key_is_type,
                    more_sites: None,
                },
            );
            if out.len() >= MAX_MATCHES_PER_BODY {
                return Ok(out);
            }
        }
    }
    Ok(out)
}
