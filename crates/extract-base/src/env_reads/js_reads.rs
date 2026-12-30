use std::sync::LazyLock;

use regex::Regex;

use super::{
    code_matches::code_matches, import_group::import_group, mask_js::mask_js,
    not_member::not_member,
};

static READ: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"\b(?:process|Deno|Bun|import\s*\.\s*meta)\s*\.\s*env\b").ok()
});
static IMPORT: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(concat!(
        r#"\bimport\s*\{([^}]*)\}\s*from\s*["']|"#,
        r#"\bconst\s*\{([^}]*)\}\s*=\s*require\s*\(\s*["']"#
    ))
    .ok()
});
static ENV: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"\benv\b").ok());

pub(crate) fn js_reads(text: &str) -> bool {
    let mask = mask_js(text);
    if code_matches(text, &mask, &READ).next().is_some() {
        return true;
    }
    let mut imported = false;
    let mut imports = Vec::new();
    for c in IMPORT.iter().flat_map(|re| re.captures_iter(&mask)) {
        let Some(group) = import_group(&c) else {
            continue;
        };
        imports.push(group.range());
        if !group.as_str().split(',').any(|name| name.trim() == "env") {
            continue;
        }
        let path = &text[c.get(0).map_or(0, |m| m.end())..];
        let module = path.split(['\'', '"']).next();
        imported |= matches!(module, Some("process" | "node:process"))
            || (c.get(1).is_some() && module == Some("bun"));
    }
    imported
        && code_matches(text, &mask, &ENV).any(|m| {
            not_member(&mask[..m.start()])
                && !imports.iter().any(|span| span.contains(&m.start()))
        })
}
