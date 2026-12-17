//! `MacroWalk::condition`.

use std::sync::LazyLock;

use regex::Regex;

use resolve_cpp_syntax::JS_SPACE_CLASS;
use crate::macro_truth::MacroTruth;
use crate::macro_walk::MacroWalk;
use shared_text::is_js_whitespace as is_js_space;

/// A decimal or `0x` hex literal with integer suffixes (fork cpp-macro-visibility.ts:311, ASCII `\d`).
static NUMBER: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(?i)^(?:0x[0-9a-f]+|[0-9]+)[ul]*$").ok());

/// `defined(X)`, `defined X`, or either negated with `!` (:312, JavaScript's `\s` and ASCII `\w`).
static DEFINED: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(&format!(r"^(!)?{JS_SPACE_CLASS}*defined{JS_SPACE_CLASS}*(?:\({JS_SPACE_CLASS}*([A-Za-z0-9_]+){JS_SPACE_CLASS}*\)|([A-Za-z0-9_]+))$")).ok()
});

impl MacroWalk<'_> {
    /// The truth of an `#if` or `#elif` expression, or of a `#define`'s value (fork `condition`,
    /// cpp-macro-visibility.ts:309-318): a number is true when nonzero; `defined` asks whether the name is defined; a
    /// lone name is its value. Anything else depends on what the walk cannot evaluate, so it is unknown.
    pub(crate) fn condition(&self, expression: &str) -> Option<bool> {
        let text = expression.trim_matches(is_js_space);
        if NUMBER.as_ref().is_some_and(|re| re.is_match(text)) {
            let digits = text.trim_end_matches(['u', 'U', 'l', 'L']);
            let digits = digits
                .strip_prefix("0x")
                .or_else(|| digits.strip_prefix("0X"))
                .unwrap_or(digits);
            return Some(digits.bytes().any(|b| b != b'0'));
        }
        if let Some(def) = DEFINED.as_ref().and_then(|re| re.captures(text)) {
            let name = def.get(2).or(def.get(3)).map_or("", |m| m.as_str());
            let known = self.definitions.get(name).and_then(|d| d.defined);
            return if def.get(1).is_some() { MacroTruth::not(known) } else { known };
        }
        let word = !text.is_empty() && text.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
        if word {
            self.definitions.get(text).and_then(|d| d.value)
        } else {
            None
        }
    }
}
