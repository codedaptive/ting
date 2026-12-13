//! `vb_imported_namespaces`: the namespaces a VB.NET file imports.

use std::sync::LazyLock;

use resolve_base_model::context::ResolutionContext;
use regex::Regex;

use crate::read_vb_project_info::read_vb_project_info;
use crate::vb_header_lines::vb_header_lines;

/// `Imports A.B` alone on its line; `[0-9A-Za-z_.]` is the fork's ASCII `[\w.]`, so an alias line does not match.
static IMPORTS: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(?i)^\s*Imports\s+([0-9A-Za-z_.]+)\s*$").ok());

/// The namespaces `file` imports, lowercased: its project's first, then its header's `Imports` lines in order, a
/// leading `global.` dropped (fork `importedNamespaces`, vbnet-receivers.ts:690-705).
pub fn vb_imported_namespaces(file: &str, ctx: &dyn ResolutionContext) -> Vec<String> {
    let mut imports = read_vb_project_info(file, ctx).imports;
    let Some(re) = IMPORTS.as_ref() else {
        return imports;
    };
    for line in vb_header_lines(file, ctx) {
        if let Some(caps) = re.captures(&line) {
            let name = caps[1].to_lowercase();
            imports.push(name.strip_prefix("global.").unwrap_or(&name).to_string());
        }
    }
    imports
}
