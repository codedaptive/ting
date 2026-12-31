use std::sync::LazyLock;

use regex::Regex;

use super::{
    code_matches::code_matches, import_group::import_group, mask_rust::mask_rust,
    not_member::not_member,
};

static USE: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"\buse\s+[^;]*;").ok());
static IMPORT: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"^use\s+std\s*::\s*env\s*::\s*(?:\{([^}]*)\}|(\w+))\s*;").ok()
});
static READ: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"\benv\s*::\s*(?:var_os|vars_os|var|vars)\b|\b(?:option_env|env)\s*!\s*[(\[{]").ok()
});
static CALL: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"\b(?:var_os|vars_os|var|vars)\s*\(").ok());
static CARGO: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r#"^\s*(?:r#*)?"CARGO_"#).ok());

pub(crate) fn rust_reads(text: &str) -> bool {
    let mask = mask_rust(text);
    let uses: Vec<_> = USE.iter().flat_map(|re| re.find_iter(&mask)).collect();
    let outside = |i| !uses.iter().any(|item| item.range().contains(&i));
    if code_matches(text, &mask, &READ)
        .any(|m| outside(m.start()) && !cargo_read(m.as_str(), &text[m.end()..]))
    {
        return true;
    }
    let names: Vec<_> = uses
        .iter()
        .filter_map(|item| IMPORT.as_ref()?.captures(item.as_str()))
        .filter_map(|c| import_group(&c))
        .flat_map(|m| m.as_str().split(',').map(str::trim))
        .collect();
    !names.is_empty()
        && code_matches(text, &mask, &CALL).any(|m| {
            let name = m.as_str().trim_end_matches('(').trim_end();
            names.contains(&name)
                && outside(m.start())
                && bare(&mask[..m.start()])
                && !cargo_read(name, &text[m.end()..])
        })
}

fn bare(before: &str) -> bool {
    let before = before.trim_end();
    not_member(before)
        && !before.ends_with("::")
        && before.split_whitespace().next_back() != Some("fn")
}

fn cargo_read(name: &str, tail: &str) -> bool {
    if name.ends_with("vars") || name.ends_with("vars_os") {
        return false;
    }
    let argument = if name.contains("::") {
        let Some(rest) = tail.trim_start().strip_prefix('(') else {
            return false;
        };
        rest
    } else {
        tail
    };
    CARGO.as_ref().is_some_and(|re| re.is_match(argument))
}
