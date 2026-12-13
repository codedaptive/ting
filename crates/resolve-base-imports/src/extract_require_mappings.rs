//! `extract_require_mappings`: CommonJS `require` bindings.

use std::sync::OnceLock;

use regex::Regex;

use resolve_base_model::types::ImportMapping;

fn require_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(concat!(
            r#"(?:\b(?:const|let|var)\s+|,\s*)(?:([A-Za-z_$][\w$]*)|\{([^}]+)\})\s*=\s*"#,
            r#"require\(\s*['"]([^'"]+)['"]\s*\)(?:\s*\.\s*([A-Za-z_$][\w$]*))?"#
        ))
        .expect("static pattern")
    })
}

fn alias_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"([A-Za-z_$][\w$]*)\s*:\s*([A-Za-z_$][\w$]*)").expect("static pattern")
    })
}

fn mapping(local: &str, exported: &str, source: &str, is_default: bool) -> ImportMapping {
    ImportMapping {
        local_name: local.into(),
        exported_name: exported.into(),
        source: source.into(),
        is_default,
        is_namespace: false,
        resolved_path: None,
    }
}

/// `const x = require('m')`, `const { a, b: c } = require('m')`, each declarator of a list (`var a = require('x'), b =
/// require('y')`), and a member of the module (`const m = require('./utils').methods`, bound as export `methods`).
pub(super) fn extract_require_mappings(content: &str) -> Vec<ImportMapping> {
    let mut out = Vec::new();
    for caps in require_re().captures_iter(content) {
        let source = &caps[3];
        if let Some(name) = caps.get(1) {
            let member = caps.get(4).map(|m| m.as_str());
            out.push(mapping(
                name.as_str(),
                member.unwrap_or("default"),
                source,
                member.is_none(),
            ));
        }
        let Some(destructured) = caps.get(2) else {
            continue;
        };
        for part in destructured.as_str().split(',').map(str::trim) {
            if let Some(alias) = alias_re().captures(part) {
                out.push(mapping(&alias[2], &alias[1], source, false));
            } else if !part.is_empty() {
                out.push(mapping(part, part, source, false));
            }
        }
    }
    out
}
