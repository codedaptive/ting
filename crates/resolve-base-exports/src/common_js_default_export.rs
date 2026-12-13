//! `common_js_default_export`: what `module.exports = ...` binds or forwards.

use std::sync::OnceLock;
use regex::Regex;
use super::exported_nodes::is_js_family_file;
use resolve_base_model::context::ResolutionContext;

fn module_exports_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(concat!(
            r#"(?m)^[ \t]*(?:exports\s*=\s*)?module\.exports\s*=\s*(?:exports\s*=\s*)?"#,
            r#"(?:require\(\s*['"]([^'"]+)['"]\s*\)\s*;?[ \t\r]*$"#,
            r#"|(?:async\s+)?function\s*\*?\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*\("#,
            r#"|class\s+([A-Za-z_$][A-Za-z0-9_$]*)"#,
            r#"|([A-Za-z_$][A-Za-z0-9_$]*)\s*;?[ \t\r]*$)"#
        ))
        .expect("static pattern")
    })
}

/// The first `module.exports = ...` statement of a JavaScript-family file, or `None` when the file has none or sets it
/// to something else (an object literal, a call).
pub fn common_js_default_export(
    file: &str,
    ctx: &dyn ResolutionContext,
) -> Option<CommonJsDefault> {
    if !is_js_family_file(file) {
        return None;
    }
    let source = ctx
        .read_file(file)
        .filter(|s| s.contains("module.exports"))?;
    let caps = module_exports_re().captures(&source)?;
    if let Some(forwarded) = caps.get(1) {
        return Some(CommonJsDefault::Source(forwarded.as_str().to_string()));
    }
    (2..=4)
        .find_map(|group| caps.get(group))
        .map(|name| CommonJsDefault::Name(name.as_str().to_string()))
}

/// What a CommonJS module sets `module.exports` to.
#[derive(Debug, Clone, PartialEq)]
pub enum CommonJsDefault {
    /// `module.exports = require('./lib/express')`: the module it forwards.
    Source(String),
    /// `module.exports = createApplication`, `= function name(`, `= class Name`: the name it binds.
    Name(String),
}
