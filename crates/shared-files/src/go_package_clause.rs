//! `go_package_clause`: the package a Go source declares.

use std::sync::OnceLock;

use regex::Regex;

/// The name in `source`'s `package` clause: the first token after its comments and build constraints. `None`
/// when there is none. A leading byte-order mark counts as space, as JavaScript's `\s` counts it.
pub fn go_package_clause(source: &str) -> Option<String> {
    static BLOCK: OnceLock<Regex> = OnceLock::new();
    static LINE: OnceLock<Regex> = OnceLock::new();
    static CLAUSE: OnceLock<Regex> = OnceLock::new();
    let block = BLOCK.get_or_init(|| Regex::new(r"(?s)/\*.*?\*/").expect("a fixed pattern"));
    let line = LINE.get_or_init(|| Regex::new(r"//[^\n]*").expect("a fixed pattern"));
    let clause = CLAUSE.get_or_init(|| {
        Regex::new(r"^[\s\x{FEFF}]*package\s+([A-Za-z_][A-Za-z0-9_]*)").expect("a fixed pattern")
    });
    let without_blocks = block.replace_all(source, " ");
    let code = line.replace_all(&without_blocks, "");
    clause.captures(&code).map(|c| c[1].to_string())
}
