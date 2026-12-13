//! `is_function_value`: the fork's `isFunctionValue` (`src/extraction/vue-options-api.ts`).

use std::sync::LazyLock;

use regex::bytes::Regex;

use ::source_files::js::is_js_space;
use ::source_files::js::js_regex;
use super::RawMember;

static FUNCTION: LazyLock<Option<Regex>> = LazyLock::new(|| js_regex(r"^(?:async\s+)?function\b", ""));
static ARROW: LazyLock<Option<Regex>> =
    LazyLock::new(|| js_regex(r"^(?:async\s*)?(?:\([^)]*\)|[A-Za-z_$][\w$]*)\s*=>", ""));

/// Whether member `m` of the script `s` (a `js_view`) has a function for its value: a method shorthand, a
/// `function (…) {…}` (async or not), or an arrow (`(a) => …`, `a => …`, async or not).
pub(crate) fn is_function_value(s: &[u8], m: &RawMember) -> bool {
    if m.shorthand {
        return true;
    }
    let value = s.get(m.value_at..m.end).unwrap_or_default();
    let value = &value[value.iter().take_while(|&&b| is_js_space(b)).count()..];
    [&FUNCTION, &ARROW].iter().any(|re| re.as_ref().is_some_and(|re| re.is_match(value)))
}
