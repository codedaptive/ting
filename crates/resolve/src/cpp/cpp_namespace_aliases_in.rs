use regex::Regex;
use std::sync::LazyLock;

static ALIAS: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"^[ \t]*namespace[ \t]+([A-Za-z_][A-Za-z0-9_]*)[ \t]*=[ \t]*(?:::)?([A-Za-z_][A-Za-z0-9_:]*)[ \t]*;")
        .ok()
});

pub(crate) fn cpp_namespace_aliases_in(source: &str) -> Vec<(String, String)> {
    let Some(alias) = ALIAS.as_ref().filter(|_| source.contains("namespace")) else {
        return Vec::new();
    };
    source
        .split(['\n', '\r', '\u{2028}', '\u{2029}'])
        .filter_map(|line| alias.captures(line))
        .map(|m| (m[1].to_owned(), m[2].to_owned()))
        .collect()
}
