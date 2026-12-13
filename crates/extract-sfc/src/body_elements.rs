//! `body_elements`: the `SFC_SCRIPT_OR_STYLE_ELEMENT` matches that `sfcElementHasBody` keeps in the fork's
//! `src/extraction/sfc-script.ts` (4fdda779).

use std::ops::Range;
use std::sync::LazyLock;

use regex::bytes::Regex;

use ::source_files::js::js_regex;

// One alternative per name gives the backreference's matches: the names differ at their first letter.
static ELEMENT: LazyLock<Option<Regex>> = LazyLock::new(|| {
    js_regex(r"<script(\s[^>]*?)?(?:/>|>[\s\S]*?</script\s*>)|<style(\s[^>]*?)?(?:/>|>[\s\S]*?</style\s*>)", "")
});

/// The whole `<script>` and `<style>` elements with a body in `view`, in source order.
/// Match before filtering: a self-closing element consumes its tag, so it cannot run to a later closing tag.
pub fn body_elements(view: &[u8]) -> Vec<Range<usize>> {
    let Some(re) = ELEMENT.as_ref() else { return Vec::new() };
    re.find_iter(view).filter(|m| !m.as_bytes().ends_with(b"/>")).map(|m| m.range()).collect()
}
