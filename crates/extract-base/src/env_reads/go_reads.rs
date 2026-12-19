use std::sync::LazyLock;

use regex::Regex;

use super::{code_matches::code_matches, mask_go::mask_go, not_member::not_member};

static READ: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(concat!(
        r"\bos\s*\.\s*(?:Getenv|LookupEnv|Environ|ExpandEnv)\b|",
        r"\bsyscall\s*\.\s*(?:Getenv|Environ)\b"
    ))
    .ok()
});
static IMPORT: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r#"\bimport\s*(?:\([^)]*\)|\.\s*["`])"#).ok());
static DOT: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r#"\.\s*["`]"#).ok());
static CALL: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"\b(?:Getenv|LookupEnv|Environ|ExpandEnv)\s*\(").ok());

pub(crate) fn go_reads(text: &str) -> bool {
    let mask = mask_go(text);
    if code_matches(text, &mask, &READ).next().is_some() {
        return true;
    }
    let mut os = false;
    let mut syscall = false;
    for item in IMPORT.iter().flat_map(|re| re.find_iter(&mask)) {
        for dot in DOT.iter().flat_map(|re| re.find_iter(item.as_str())) {
            let path = &text[item.start() + dot.end() - 1..];
            os |= path.starts_with("\"os\"") || path.starts_with("`os`");
            syscall |= path.starts_with("\"syscall\"") || path.starts_with("`syscall`");
        }
    }
    (os || syscall)
        && code_matches(text, &mask, &CALL).any(|m| {
            not_member(&mask[..m.start()])
                && (os || m.as_str().starts_with("Getenv") || m.as_str().starts_with("Environ"))
        })
}
