//! `go_mod_module_path`: the module path a `go.mod` declares.

use std::sync::LazyLock;

use regex::Regex;

// A line holding only `module <path>`; matched after line comments are removed. A compile error yields no path.
static MODULE: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"(?m)^\s*module\s+(\S+)\s*$"));

/// The path of the `module` directive in `go.mod` text, without surrounding quotes; `None` when there is no directive
/// or its path is empty (fork `src/resolution/go-module.ts:32-49`, `loadGoModule`). `// module x` is not a directive.
pub(super) fn go_mod_module_path(text: &str) -> Option<String> {
    let stripped = text
        .split('\n')
        .map(|line| line.split_once("//").map_or(line, |(code, _)| code))
        .collect::<Vec<_>>()
        .join("\n");
    let caps = MODULE.as_ref().ok()?.captures(&stripped)?;
    let raw = caps.get(1)?.as_str();
    let raw = raw.strip_prefix(['"', '\'']).unwrap_or(raw);
    let path = raw.strip_suffix(['"', '\'']).unwrap_or(raw);
    (!path.is_empty()).then(|| path.to_string())
}
