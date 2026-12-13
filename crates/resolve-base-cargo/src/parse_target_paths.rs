//! `parse_target_paths`: the target roots a manifest places with a `path` (fork 4fdda779).

use std::sync::OnceLock;

use regex::Regex;

use super::rust_target_paths::RustTargetPaths;

fn path_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#"^path\s*=\s*["']([^"'\n]+)["']"#).expect("literal regex"))
}

#[derive(Clone, Copy)]
enum TargetTable {
    Lib,
    Bin,
    Other,
}

/// The explicit `[lib]`, `[[bin]]`, `[[example]]`, `[[test]]` and `[[bench]]` paths as written, with backslashes
/// changed to `/` (fork 4fdda779 `parseTargetPaths`). A `#` comment is cut from each line first.
pub fn parse_target_paths(cargo_toml: &str) -> RustTargetPaths {
    let mut out = RustTargetPaths::default();
    let mut table = None;
    for raw in cargo_toml.lines() {
        let line = raw.split('#').next().unwrap_or_default().trim();
        if line.starts_with('[') {
            table = match line {
                "[lib]" => Some(TargetTable::Lib),
                "[[bin]]" => Some(TargetTable::Bin),
                "[[example]]" | "[[test]]" | "[[bench]]" => Some(TargetTable::Other),
                _ => None,
            };
            continue;
        }
        let Some(table) = table else {
            continue;
        };
        let Some(at) = path_re().captures(line).and_then(|c| c.get(1)) else {
            continue;
        };
        let at = at.as_str().replace('\\', "/");
        match table {
            TargetTable::Lib => out.lib = Some(at),
            TargetTable::Bin => out.bins.push(at),
            TargetTable::Other => out.others.push(at),
        }
    }
    out
}
