use std::sync::LazyLock;

use regex::Regex;

use super::{
    code_matches::code_matches, import_group::import_group, mask_python::mask_python,
    not_member::not_member,
};

static OS: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"\bos\s*\.\s*(?:environb|environ|getenvb|getenv)\b").ok()
});
static IMPORT: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"\bfrom\s+os\s+import\s*(?:\(([^)]*)\)|([^;\n]+))").ok()
});
static NAME: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"\b(?:environb|environ|getenvb|getenv)\b").ok());

pub(crate) fn python_reads(text: &str) -> bool {
    let mask = mask_python(text);
    if code_matches(text, &mask, &OS).any(|m| not_member(&mask[..m.start()])) {
        return true;
    }
    let mut imports = Vec::new();
    let mut names = Vec::new();
    for c in IMPORT.iter().flat_map(|re| re.captures_iter(&mask)) {
        if let Some(group) = import_group(&c) {
            imports.push(group.range());
            names.extend(group.as_str().split(',').map(str::trim));
        }
    }
    !names.is_empty()
        && code_matches(text, &mask, &NAME).any(|m| {
            names.contains(&m.as_str())
                && not_member(&mask[..m.start()])
                && !imports.iter().any(|span| span.contains(&m.start()))
        })
}
