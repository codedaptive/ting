//! The calls an inline handler's body makes (fork 4fdda779 src/resolution/frameworks/express.ts:39-83).

use regex::Regex;
use std::sync::LazyLock;

// express.ts:41-50: Express request and response methods and common JavaScript builtins, framework noise rather
// than the business flow a route's edges should show.
const RESERVED_CALLS: [&str; 63] = [
    "json", "jsonp", "send", "sendStatus", "sendFile", "status", "end", "redirect", "render", "set", "get", "header",
    "type", "format", "attachment", "download", "cookie", "clearCookie", "append", "location", "vary", "links",
    "accepts", "is", "next", "then", "catch", "finally", "resolve", "reject", "all", "race", "map", "filter",
    "forEach", "reduce", "find", "push", "pop", "slice", "splice", "includes", "keys", "values", "entries", "assign",
    "parse", "stringify", "log", "error", "warn", "info", "String", "Number", "Boolean", "Array", "Object", "Date",
    "Math", "JSON", "Promise", "require", "fail",
];

// express.ts:53-55: keywords a `name(` scan would otherwise read as calls.
const JS_KEYWORDS: [&str; 19] = [
    "if", "for", "while", "switch", "function", "async", "return", "typeof", "await", "new", "do", "else", "with",
    "yield", "void", "delete", "in", "super", "import",
];

// express.ts:67: a call with its receiver chain. `\w` is ASCII, as in JavaScript.
static CALL: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"((?:[A-Za-z_$][A-Za-z0-9_$]*\s*\??\.\s*)*)([A-Za-z_$][A-Za-z0-9_$]*)\s*\(").ok()
});

// express.ts:76: `function name(` declares `name`. `\b` is ASCII, as in JavaScript.
static FUNCTION_BEFORE: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(?-u:\b)function\s*\*?\s*$").ok());

// express.ts:76: the declaration check reads the 12 UTF-16 units before the name.
const DECLARATION_WINDOW: usize = 12;

/// Each call name in `body` once, in order of first appearance, with its receiver chain when it has one
/// (`userService.load`, from `userService ?. load(`). A call on an expression's result (`a.b().c(`) names nothing,
/// a bare keyword (`if (`) or declared name (`function helper(`) is no call, and a method in `RESERVED_CALLS` is
/// dropped whatever its receiver.
pub(crate) fn handler_call_names(body: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let Some(call) = CALL.as_ref() else {
        return out;
    };
    for caps in call.captures_iter(body) {
        let (Some(whole), Some(chain), Some(method)) = (caps.get(0), caps.get(1), caps.get(2)) else {
            continue;
        };
        let receiver: String = chain.as_str().chars().filter(|c| !c.is_whitespace() && *c != '?').collect();
        let receiver = receiver.strip_suffix('.').unwrap_or(&receiver);
        if receiver.is_empty() && is_not_a_bare_call(body, whole.start(), method.as_str()) {
            continue;
        }
        let name = if receiver.is_empty() { method.as_str().to_string() } else { format!("{receiver}.{}", method.as_str()) };
        if !RESERVED_CALLS.contains(&method.as_str()) && !out.contains(&name) {
            out.push(name);
        }
    }
    out
}

/// A receiverless `method(` at byte `at` of `body` that is a member of an expression, a keyword, or a declared
/// function's name (express.ts:72-76).
fn is_not_a_bare_call(body: &str, at: usize, method: &str) -> bool {
    let before = &body[..at];
    if before.trim_end().ends_with('.') || JS_KEYWORDS.contains(&method) {
        return true;
    }
    let mut units = 0;
    let window_start = before
        .char_indices()
        .rev()
        .take_while(|(_, c)| {
            units += c.len_utf16();
            units <= DECLARATION_WINDOW
        })
        .last()
        .map_or(at, |(i, _)| i);
    FUNCTION_BEFORE.as_ref().is_some_and(|re| re.is_match(&before[window_start..]))
}
