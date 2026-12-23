use super::is_static_word::is_static_word;
use regex::Regex;
use std::sync::LazyLock;

static GLOBAL_USING: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"(?m)^[\s\x{FEFF}]*global\s+using\s+([A-Za-z0-9_.]+)\s*;"));

pub(crate) fn csharp_global_usings_in(text: &str) -> Vec<String> {
    let Ok(global_using) = &*GLOBAL_USING else {
        return Vec::new();
    };
    global_using
        .captures_iter(text)
        .filter_map(|c| c.get(1))
        .map(|m| m.as_str())
        .filter(|name| !is_static_word(name))
        .map(str::to_owned)
        .collect()
}
