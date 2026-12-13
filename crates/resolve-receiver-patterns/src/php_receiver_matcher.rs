//! `php_receiver_matcher`: reads a PHP receiver's type off a line that declares it.

use resolve_base_cache::cached_regex::cached_regex;

/// A type as PHP writes it, captured, a namespace `\` allowed (`\w` ASCII, as JavaScript's); the property patterns
/// (`php_property_type`) read the same shape.
pub const TYPED: &str = r"([A-Za-z_\\][A-Za-z0-9_\\]*)";

/// The raw types a PHP line declares `receiver` with, one per fork PHP pattern that matches
/// (`buildLocalReceiverTypePatterns`, name-matcher.ts:22885-22891), in the fork's order: `$receiver = new Type` and a
/// typed parameter or `catch` variable `Type $receiver` (by reference `&$receiver` too), a namespace `\` allowed in
/// the type. The first pattern leaves the start of the name open (`\$?` with no word boundary before the name), so
/// `$xlg = new Foo` declares `lg` as the fork reads it; the second needs a word boundary before the type, so a typed
/// parameter `\App\Logger $lg` gives `App\Logger`, its leading `\` dropped. `\w` and `\b` are ASCII, as JavaScript's. `None` when the
/// receiver cannot form a pattern. Each capture is the written type (`\App\Logger`), not yet normalized.
pub fn php_receiver_matcher(receiver: &str) -> Option<impl Fn(&str) -> Vec<String>> {
    let r = regex::escape(receiver);
    let b = r"(?-u:\b)";
    let patterns = [
        format!(r"\$?{r}{b}\s*=\s*new\s+{TYPED}"),
        format!(r"{b}{TYPED}\s+&?\${r}{b}"),
    ]
    .iter()
    .map(|p| cached_regex(p))
    .collect::<Option<Vec<_>>>()?;
    Some(move |line: &str| {
        patterns
            .iter()
            .filter_map(|p| p.captures(line).map(|c| c[1].to_string()))
            .collect()
    })
}
