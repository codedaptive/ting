//! The paths a mapping annotation's arguments declare (fork 4fdda779 src/resolution/frameworks/java.ts:541-559).

use shared_text::is_js_whitespace as is_js_space;
use regex::Regex;
use std::collections::HashMap;
use std::sync::LazyLock;

// java.ts:547: one attribute, `name = value` or a bare value, keeping Java `{...}` and Kotlin `[...]` arrays and
// quoted URI variables whole. `\w` is ASCII, as in the fork.
static ARGUMENT: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(
        r#"(?:^|,)\s*(?:([A-Za-z0-9_]+)\s*=\s*)?(\{(?:[^"'}]|"[^"]*"|'[^']*')*\}|\[(?:[^"'\]]|"[^"]*"|'[^']*')*\]|"[^"]*"|'[^']*'|[^,]+)"#,
    )
    .ok()
});

// java.ts:553 without its `(?=,|$)` lookahead, which `regex` lacks: `array_values` checks what follows instead.
static VALUE: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r#"(?:^|,)\s*(?:"([^"]*)"|'([^']*)'|([A-Za-z0-9_.]+))\s*"#).ok()
});

/// The values of one attribute's array (or single value), string literals as written and names looked up by their
/// last dotted part in `consts`; a name `consts` lacks gives nothing. A match not followed by `,` or the end is
/// dropped and the scan resumes one byte after where it began: no shorter reading of the same start could end at
/// a `,` (the next byte would be whitespace or part of the name), so this is the lookahead's answer.
fn array_values(scope: &str, consts: &HashMap<String, String>, paths: &mut Vec<String>) {
    let Some(value) = VALUE.as_ref() else {
        return;
    };
    let mut at = 0;
    while let Some(caps) = value.captures_at(scope, at) {
        let Some(whole) = caps.get(0) else {
            return;
        };
        if !matches!(scope.as_bytes().get(whole.end()), None | Some(b',')) {
            // A match starts at 0 or at an ASCII `,`, so one byte on is a char boundary.
            at = whole.start() + 1;
            continue;
        }
        at = whole.end();
        let path = caps.get(1).or_else(|| caps.get(2)).map(|m| m.as_str().to_string()).or_else(|| {
            let name = caps.get(3)?.as_str();
            consts.get(name.rsplit('.').next().unwrap_or(name)).cloned()
        });
        paths.extend(path);
    }
}

/// Every path in `value` / `path` attributes and bare values, in order and without repeats; `[""]` when no
/// attribute declares a path (the mapping inherits its prefix), and empty when every declared path is a name
/// `consts` lacks. Strings in `produces`, `consumes` and the other attributes are never paths.
pub(crate) fn parse_mapping_paths(args: &str, consts: &HashMap<String, String>) -> Vec<String> {
    let Some(argument) = ARGUMENT.as_ref() else {
        return vec![String::new()];
    };
    let mut paths = Vec::new();
    let mut has_paths = false;
    for caps in argument.captures_iter(args) {
        if caps.get(1).is_some_and(|name| !matches!(name.as_str(), "value" | "path")) {
            continue;
        }
        has_paths = true;
        let raw = caps.get(2).map_or("", |m| m.as_str()).trim_matches(is_js_space);
        let raw = raw.strip_prefix(['{', '[']).unwrap_or(raw);
        let scope = raw.strip_suffix(['}', ']']).unwrap_or(raw).trim_matches(is_js_space);
        // An explicitly empty path array also inherits the prefix.
        if scope.is_empty() {
            paths.push(String::new());
        }
        array_values(scope, consts, &mut paths);
    }
    if !has_paths {
        return vec![String::new()];
    }
    let mut unique: Vec<String> = Vec::with_capacity(paths.len());
    for path in paths {
        if !unique.contains(&path) {
            unique.push(path);
        }
    }
    unique
}
