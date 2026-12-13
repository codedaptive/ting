//! `vb_import_aliases`: a VB.NET file's import aliases.

use std::collections::HashMap;
use std::sync::LazyLock;

use resolve_base_model::context::ResolutionContext;
use regex::Regex;

use resolve_vbnet_source::vb_header_lines;
use resolve_vbnet_types::{VbType, read_vb_type};

/// `Imports Alias = Target`; `[0-9A-Za-z_]` is the fork's ASCII `\w`.
static ALIAS: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(?i)^\s*Imports\s+([A-Za-z_][0-9A-Za-z_]*)\s*=\s*(.+)$").ok());

/// `file`'s import aliases (`Imports TDJob = SCrawler.DownloadObjects.TDownloader.Job`) from its header lines, by
/// lowercased alias, each to the type its target reads as; a later line of one alias wins (fork `importAliases`,
/// vbnet-receivers.ts:707-723).
pub(crate) fn vb_import_aliases(file: &str, ctx: &dyn ResolutionContext) -> HashMap<String, VbType> {
    let mut aliases = HashMap::new();
    let Some(re) = ALIAS.as_ref() else {
        return aliases;
    };
    for line in vb_header_lines(file, ctx) {
        let Some(caps) = re.captures(&line) else {
            continue;
        };
        if let Some(target) = read_vb_type(&caps[2], 0) {
            aliases.insert(caps[1].to_lowercase(), target);
        }
    }
    aliases
}
