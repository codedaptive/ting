//! `objc_receiver_matcher`: reads an Objective-C receiver's type off a line that declares it.

use regex::Regex;

use resolve_base_cache::cached_regex::cached_regex;

/// The first match of `pattern` in `line` whose text after it does not open a call, tried from each start in turn as
/// the fork's `(?!\s*\()` look-ahead (name-matcher.ts:22823) makes a backtracking engine do: `Foo *rs(void);`
/// declares a function, not a local.
fn first_not_called(pattern: &Regex, line: &str) -> Option<String> {
    let mut at = 0;
    while let Some(c) = pattern.captures_at(line, at) {
        let whole = c.get(0)?;
        if !line[whole.end()..].trim_start().starts_with('(') {
            return Some(c[1].to_string());
        }
        at = whole.start() + line[whole.start()..].chars().next()?.len_utf8();
    }
    None
}

/// The raw types an Objective-C line declares `receiver` with, one per fork Objective-C receiver pattern that matches
/// (name-matcher.ts:22819-22826), in the fork's order: a declaration `Type *receiver` that is not a function's
/// (`FMResultSet *rs = …`, `NSString * _Nullable name;`, a block's `^(FMResultSet *rs)`, type arguments written as
/// `<…>` or as ObjFW's `OF_GENERIC(…)` macro), then a method parameter `(nullable Type *)receiver`. `None` when the
/// receiver name cannot form a pattern. Each capture is the class name, not yet normalized.
pub fn objc_receiver_matcher(receiver: &str) -> Option<impl Fn(&str) -> Vec<String>> {
    let r = regex::escape(receiver);
    let w = r"[A-Za-z0-9_]";
    let b = r"(?-u:\b)";
    let declared = cached_regex(&format!(
        r"{b}([A-Z]{w}*)\s*(?:<[^<>;]*>\s*|[A-Z][A-Z0-9_]*\s*\([^;{{}}]*?\)\s*)?\*\s*(?:(?:_Nullable|_Nonnull|__strong|__weak|__unsafe_unretained|const)\s+)*{r}{b}"
    ))?;
    let parameter = cached_regex(&format!(
        r"\(\s*(?:(?:nullable|nonnull|__kindof)\s+)*([A-Z]{w}*)\s*(?:<[^<>)]*>\s*|[A-Z][A-Z0-9_]*\s*\([^()]*\)\s*)?\*[^)]*\)\s*{r}{b}"
    ))?;
    Some(move |line: &str| {
        let mut found = Vec::new();
        if let Some(t) = first_not_called(&declared, line) {
            found.push(t);
        }
        if let Some(c) = parameter.captures(line) {
            found.push(c[1].to_string());
        }
        found
    })
}
