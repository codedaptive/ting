//! `derive_project_name_tokens`: the fork's `deriveProjectNameTokens` (query-utils.ts:29-54, #720).

use std::collections::HashSet;
use std::path::{Component, Path, PathBuf};
use std::sync::OnceLock;

use regex::Regex;

use search_scoring::normalize_name_token;

/// Shorter names (`api`, `app`, `core`, `web`) collide with real query terms too often to down-weight.
const MIN_PROJECT_TOKEN_CHARS: usize = 5;

/// The normalized names of the project as a whole, each kept when 5+ characters: the last `/` segment of the
/// `go.mod` module, the `package.json` name without an `@scope/`, and the name of the resolved root directory. A
/// missing or unreadable manifest adds nothing.
pub fn derive_project_name_tokens(project_root: &Path) -> HashSet<String> {
    let mut tokens = HashSet::new();
    let mut add = |raw: &str| {
        let norm = normalize_name_token(raw);
        if norm.len() >= MIN_PROJECT_TOKEN_CHARS {
            tokens.insert(norm);
        }
    };
    if let Some(module) = read_text(&project_root.join("go.mod")).and_then(|t| go_module(&t)) {
        add(module.rsplit('/').next().unwrap_or(""));
    }
    if let Some(name) = read_text(&project_root.join("package.json")).and_then(|t| package_name(&t))
    {
        add(&name);
    }
    if let Some(dir) = resolved_basename(project_root) {
        add(&dir);
    }
    tokens
}

/// The file as text (invalid UTF-8 replaced, as Node's `utf-8` read does), or None when it cannot be read.
fn read_text(path: &Path) -> Option<String> {
    std::fs::read(path)
        .ok()
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
}

/// The module path of `module <path>` (the fork's `/^\s*module\s+(\S+)/m`, JavaScript whitespace).
fn go_module(text: &str) -> Option<String> {
    static MODULE: OnceLock<Regex> = OnceLock::new();
    const S: &str = r"\t\n\x0B\x0C\r \xA0\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}";
    let re = MODULE.get_or_init(|| {
        Regex::new(&format!(r"(?m)^[{S}]*module[{S}]+([^{S}]+)")).expect("valid regex")
    });
    // JavaScript's `^` also starts a line after `\r`, U+2028 and U+2029; all three are whitespace to the pattern,
    // so reading them as `\n` changes no match but where `^` may start.
    let text = text.replace(['\r', '\u{2028}', '\u{2029}'], "\n");
    re.captures(&text).map(|c| c[1].to_string())
}

/// The `name` of a `package.json` when the file parses and the name is a string, an `@scope/` prefix removed.
fn package_name(text: &str) -> Option<String> {
    let value: serde_json::Value = serde_json::from_str(text).ok()?;
    let name = value.get("name")?.as_str()?;
    match name.strip_prefix('@').and_then(|rest| rest.split_once('/')) {
        Some((scope, rest)) if !scope.is_empty() => Some(rest.to_string()),
        _ => Some(name.to_string()),
    }
}

/// The last segment of the root made absolute and normalized, as Node's `path.basename(path.resolve(root))`.
fn resolved_basename(root: &Path) -> Option<String> {
    let absolute = if root.is_absolute() {
        root.to_path_buf()
    } else {
        std::env::current_dir().ok()?.join(root)
    };
    let mut parts: Vec<PathBuf> = Vec::new();
    for component in absolute.components() {
        match component {
            Component::Normal(part) => parts.push(PathBuf::from(part)),
            Component::ParentDir => {
                parts.pop();
            }
            _ => {}
        }
    }
    parts.last().map(|p| p.to_string_lossy().into_owned())
}
