//! `go_method_types`: a Go method's parameter and result types, comparable across packages (fork 4fdda779,
//! callback-synthesizer.ts:986-1022, `GO_TYPE_WORDS`, `goItemTypes`, `goComparableType` and `goMethodTypes`).

use std::sync::LazyLock;

use regex::Regex;

use crate::go_signature_parts::go_signature_parts;

// The fork's `\w` and `\b` are ASCII, so these spell them `[A-Za-z0-9_]` and `(?-u:\b)`. A compile error in any of
// them leaves its step undone.
static NAMED_ITEM: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"^([A-Za-z_][A-Za-z0-9_]*)\s+(\S(?s:.)*)$"));
static HOLDS_LIST: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"(?-u:\b)func\(|(?-u:\b)struct\{|(?-u:\b)interface\{"));
static QUALIFIER: LazyLock<Result<Regex, regex::Error>> = LazyLock::new(|| Regex::new(r"[A-Za-z_][A-Za-z0-9_]*\."));
static UINT8: LazyLock<Result<Regex, regex::Error>> = LazyLock::new(|| Regex::new(r"(?-u:\b)uint8(?-u:\b)"));
static INT32: LazyLock<Result<Regex, regex::Error>> = LazyLock::new(|| Regex::new(r"(?-u:\b)int32(?-u:\b)"));

/// Words that start a Go type, in a parameter that could otherwise read as a name and its type (`chan int`).
const GO_TYPE_WORDS: [&str; 5] = ["func", "chan", "map", "struct", "interface"];

/// A Go method's parameter types then its result types, each as `go_comparable_type` gives it, in one list. `None`
/// when the signature doesn't read (`go_signature_parts`).
pub(crate) fn go_method_types(signature: Option<&str>) -> Option<Vec<Option<String>>> {
    let (params, results) = go_signature_parts(signature)?;
    let types = go_item_types(&params).into_iter().chain(go_item_types(&results));
    Some(types.map(|t| go_comparable_type(&t)).collect())
}

/// The types of a parameter or result list's items: `ctx context.Context` is a `context.Context`, the `a` of
/// `a, b int` an `int` (the type of the next named item), and in a list with no names each item is a type.
fn go_item_types(items: &[String]) -> Vec<String> {
    let named: Vec<Option<String>> = items.iter().map(|item| named_type(item)).collect();
    if named.iter().all(Option::is_none) {
        return items.to_vec();
    }
    let mut types = vec![String::new(); items.len()];
    let mut current = String::new();
    for (slot, named) in types.iter_mut().zip(named).rev() {
        if let Some(t) = named {
            current = t;
        }
        slot.clone_from(&current);
    }
    types
}

/// The type of an item written as a name and its type, unless the first word starts a type (`chan int`).
fn named_type(item: &str) -> Option<String> {
    let caps = NAMED_ITEM.as_ref().ok()?.captures(item)?;
    (!GO_TYPE_WORDS.contains(&&caps[1])).then(|| caps[2].to_string())
}

/// A Go type as two declarations can compare it: no spaces, `interface{}` as `any`, no package qualifiers (the two
/// may sit in different packages and write `Context` and `caddy.Context`), `uint8` as `byte` and `int32` as `rune`.
/// `None` for a type holding a list of its own (a `func`, a `struct`, a non-empty `interface`), whose text differs
/// by more than that.
fn go_comparable_type(written: &str) -> Option<String> {
    let flat = written.split_whitespace().collect::<String>().replace("interface{}", "any");
    if HOLDS_LIST.as_ref().is_ok_and(|r| r.is_match(&flat)) {
        return None;
    }
    let bare = replace(&QUALIFIER, &flat, "");
    Some(replace(&INT32, &replace(&UINT8, &bare, "byte"), "rune"))
}

/// Every match of `re` in `text` replaced by `with`; the text unchanged when `re` did not compile.
fn replace(re: &Result<Regex, regex::Error>, text: &str, with: &str) -> String {
    re.as_ref().map_or_else(|_| text.to_string(), |r| r.replace_all(text, with).into_owned())
}
