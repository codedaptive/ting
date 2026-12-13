/// Port of grep-core.ts `normalizeGrepPrefix`: POSIX separators, no leading `./` or trailing `/`.
pub fn normalize_grep_prefix(prefix: &str) -> String {
    let normalized = prefix.replace('\\', "/");
    let mut prefix = normalized.as_str();
    while let Some(rest) = prefix.strip_prefix("./") {
        prefix = rest;
    }
    prefix.trim_end_matches('/').to_owned()
}
