//! `mask_sfc`: the masking step of the fork's `vueTemplateCalls` (`src/extraction/vue-template-calls.ts`).

use std::sync::LazyLock;

use regex::bytes::Regex;

use ::source_model::js::js_regex;
use ::source_model::js::js_view;
use extract_base::components::body_elements;

static COMMENT: LazyLock<Option<Regex>> = LazyLock::new(|| js_regex(r"<!--[\s\S]*?-->", ""));

/// `units` (a component file, UTF-16) with every `<script>` and `<style>` element with a body, then every HTML
/// comment left, turned to spaces unit by unit, newlines kept: every offset and line stays where it was.
/// Self-closing elements are not masked as blocks, so their attributes remain markup unless inside a masked span.
pub(crate) fn mask_sfc(units: &[u16]) -> Vec<u16> {
    let mut out = units.to_vec();
    for range in body_elements(&js_view(units)) {
        out[range].iter_mut().filter(|u| **u != u16::from(b'\n')).for_each(|u| *u = u16::from(b' '));
    }
    if let Some(re) = COMMENT.as_ref() {
        let view = js_view(&out);
        for m in re.find_iter(&view) {
            out[m.range()].iter_mut().filter(|u| **u != u16::from(b'\n')).for_each(|u| *u = u16::from(b' '));
        }
    }
    out
}
