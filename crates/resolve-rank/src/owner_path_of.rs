//! `owner_path_of`: dotted package clauses and qualified owners for a supertype's written qualifier.

use std::sync::OnceLock;

use regex::Regex;

use resolve_base_model::context::ResolutionContext;
use shared_model::Node;

/// Joins every package clause with the qualified name's owners, applying the fork's value-based duplicate filter.
pub fn owner_path_of(n: &Node, ctx: &dyn ResolutionContext) -> String {
    static PACKAGE: OnceLock<Option<Regex>> = OnceLock::new();
    let source = ctx.read_file(&n.file_path).unwrap_or_default();
    let package = PACKAGE
        .get_or_init(|| Regex::new(r"(?m)^\s*package\s+([A-Za-z0-9_.]+)\s*;?\s*$").ok())
        .as_ref()
        .map(|re| {
            re.captures_iter(&source)
                .map(|c| c[1].to_owned())
                .collect::<Vec<_>>()
                .join(".")
        })
        .unwrap_or_default();
    let owners = n
        .qualified_name
        .rfind("::")
        .filter(|cut| *cut > 0)
        .map(|cut| n.qualified_name[..cut].replace("::", "."))
        .unwrap_or_default();
    // The fork filters by segment value: when owners equal the package, both segments disappear.
    [package.as_str(), owners.as_str()]
        .into_iter()
        .filter(|p| {
            !p.is_empty()
                && !(!package.is_empty() && *p == owners && owners.starts_with(&package))
        })
        .collect::<Vec<_>>()
        .join(".")
}
