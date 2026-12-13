//! `local_export_aliases`: the names a file's local export clauses and CommonJS exports bind.

use std::sync::OnceLock;

use regex::Regex;

fn clause_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"export\s*\{([^}]*)\}[ \t\r]*([;\n])").expect("static pattern"))
}

fn member_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(concat!(
            r"(?m)^[ \t]*(?:module\.)?exports\.([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*",
            r"(?:(?:async\s+)?function\s*\*?\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*\(",
            r"|class\s+([A-Za-z_$][A-Za-z0-9_$]*)",
            r"|([A-Za-z_$][A-Za-z0-9_$]*)\s*;?[ \t\r]*$)"
        ))
        .expect("static pattern")
    })
}

fn object_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?m)^[ \t]*module\.exports\s*=\s*\{([^{}]*)\}").expect("static pattern")
    })
}

fn is_ident(text: &str) -> bool {
    let mut chars = text.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_' || c == '$')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$')
}

/// `name as alias` with both identifiers, or `name` alone: (local, exported).
fn parse_specifier(specifier: &str) -> Option<(String, String)> {
    if let Some((local, exported)) = specifier.split_once(char::is_whitespace) {
        let exported = exported.trim_start().strip_prefix("as")?;
        let exported = exported.strip_prefix(char::is_whitespace)?.trim();
        return (is_ident(local) && is_ident(exported))
            .then(|| (local.to_string(), exported.to_string()));
    }
    is_ident(specifier).then(|| (specifier.to_string(), specifier.to_string()))
}

/// (exported name, local name) pairs a file declares without `from`: `export { realImpl as alias }`, `export {
/// realImpl }` (type-only specifiers skipped: they carry no runtime call), CommonJS `exports.name = impl`,
/// `module.exports.x = function x(`, `exports.Router = class Router`, and `module.exports = { parse, format:
/// formatDate }`. In the fork's order: clauses, then member assignments, then the object form.
pub fn local_export_aliases(content: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for caps in clause_re().captures_iter(content) {
        // `export { a } from './x'` is a re-export: the clause is followed by `from` on the same line.
        let stop = caps.get(2).map_or(0, |m| m.start());
        if content[stop..].trim_start().starts_with("from") {
            continue;
        }
        for raw in caps[1].split(',') {
            let specifier = raw.trim();
            if specifier.is_empty()
                || specifier.starts_with("type ")
                || specifier.starts_with("type\t")
            {
                continue;
            }
            if let Some((local, exported)) = parse_specifier(specifier) {
                out.push((exported, local));
            }
        }
    }
    for caps in member_re().captures_iter(content) {
        // `class extends X` is no named class.
        if caps.get(3).is_some_and(|m| m.as_str() == "extends") {
            continue;
        }
        if let Some(local) = (2..=4).find_map(|g| caps.get(g)) {
            out.push((caps[1].to_string(), local.as_str().to_string()));
        }
    }
    for caps in object_re().captures_iter(content) {
        for raw in caps[1].split(',') {
            let (name, local) = match raw.split_once(':') {
                Some((name, local)) => (name.trim(), local.trim()),
                None => (raw.trim(), raw.trim()),
            };
            if is_ident(name) && is_ident(local) {
                out.push((name.to_string(), local.to_string()));
            }
        }
    }
    out
}
