//! `root_template`: the fork's `rootTemplate` (`src/extraction/vue-template-calls.ts`).

use std::ops::Range;
use std::sync::LazyLock;

use regex::bytes::Regex;

use ::source_files::js::is_js_space;
use ::source_files::js::js_regex;

/// The fork's `/<(\/?)template(?=[\s/>])((?:[^>"']|"[^"]*"|'[^']*')*)>/g` without the lookahead: a space or `/`
/// after the name is the first unit of the attributes, and a `>` ends the tag at once, which is what the lookahead
/// admits.
static TEMPLATE_TAG: LazyLock<Option<Regex>> =
    LazyLock::new(|| js_regex(r#"<(/?)template((?:[\s/](?:[^>"']|"[^"]*"|'[^']*')*)?)>"#, ""));
static LANG: LazyLock<Option<Regex>> = LazyLock::new(|| js_regex(r#"\blang\s*=\s*["']?([\w-]+)"#, ""));

/// The content range of the root `<template>` of the masked component file `s` (a `js_view`): from just past the
/// first opening `<template>` tag that is not self-closed to the start of the closing tag that balances it, nested
/// `<template>`s counted (to the end of the file when none does). None without one, or when its `lang` is not
/// `html` (any case): a Pug template is not HTML.
pub(crate) fn root_template(s: &[u8]) -> Option<Range<usize>> {
    let (tag, lang) = (TEMPLATE_TAG.as_ref()?, LANG.as_ref()?);
    let self_closed = |attrs: &[u8]| attrs.iter().rposition(|&b| !is_js_space(b)).is_some_and(|i| attrs[i] == b'/');
    let mut start = None;
    let mut depth = 0usize;
    for caps in tag.captures_iter(s) {
        let (Some(whole), Some(slash), Some(attrs)) = (caps.get(0), caps.get(1), caps.get(2)) else { continue };
        let closing = !slash.is_empty();
        let attrs = attrs.as_bytes();
        match start {
            None => {
                if closing || self_closed(attrs) {
                    continue;
                }
                if let Some(value) = lang.captures(attrs).and_then(|c| c.get(1)) {
                    if !value.as_bytes().eq_ignore_ascii_case(b"html") {
                        return None;
                    }
                }
                start = Some(whole.end());
                depth = 1;
            }
            Some(begin) if closing => {
                depth -= 1;
                if depth == 0 {
                    return Some(begin..whole.start());
                }
            }
            Some(_) if !self_closed(attrs) => depth += 1,
            Some(_) => {}
        }
    }
    start.map(|begin| begin..s.len())
}
