//! `default_export_binding`: the binding a module's default export is as a whole, read from its content alone.

use std::sync::OnceLock;

use regex::Regex;

use super::local_export_aliases::local_export_aliases;

/// `export default Name` at a line start or after a `;`, closed by a `;` or the line's end. Identifier classes are
/// spelled out because the fork's JavaScript `\w` is ASCII-only and Rust's is Unicode.
fn statement_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?m)(?:^|;)\s*export\s+default\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*(?:;|$)")
            .expect("static pattern")
    })
}

/// The binding a module's default export is as a whole (fork `defaultExportBinding`): `export default Page;`, else
/// the local name a clause or CommonJS assignment exports as `default` (`export { Page as default }`,
/// `exports.default = Page`). `None` for a declaration or an expression: `export default withAuth(Page)` hands over a
/// call, whose first identifier is no binding of the module's. Unlike `stated_default_export` it needs no resolution
/// context and checks no node: the name may be one the file only imports. Comments are not blanked (as in the fork).
pub fn default_export_binding(content: &str) -> Option<String> {
    if let Some(caps) = statement_re().captures(content) {
        return Some(caps[1].to_string());
    }
    local_export_aliases(content)
        .into_iter()
        .find(|(exported, _)| exported == "default")
        .map(|(_, local)| local)
}
