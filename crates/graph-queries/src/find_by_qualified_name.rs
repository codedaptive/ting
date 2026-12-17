//! `GraphQueryManager::find_by_qualified_name`: symbols whose qualified name matches a wildcard pattern.

use regex::Regex;

use ::shared_model::Node;
use ::shared_model::NodeKind;

use super::graph_query_manager::GraphQueryManager;

/// The kinds searched, in this order (the fork's list).
const KINDS: [NodeKind; 8] = [
    NodeKind::Class,
    NodeKind::Union,
    NodeKind::Function,
    NodeKind::Method,
    NodeKind::Interface,
    NodeKind::TypeAlias,
    NodeKind::Variable,
    NodeKind::Constant,
];

/// The pattern as an anchored regex: `*` is any run of characters, `?` one character, the rest literal. `None`
/// when the regex would pass the regex crate's compiled size limit (a very long pattern).
fn pattern_regex(pattern: &str) -> Option<Regex> {
    let mut body = String::from("^");
    for c in pattern.chars() {
        match c {
            '*' => body.push_str(".*"),
            '?' => body.push('.'),
            other => body.push_str(&regex::escape(other.encode_utf8(&mut [0; 4]))),
        }
    }
    body.push('$');
    Regex::new(&body).ok()
}

impl GraphQueryManager<'_> {
    /// Nodes of the fork's eight symbol kinds whose qualified name matches `pattern` as a whole, kind by kind in
    /// that list's order, each kind in file, line, id order. A pattern too long to compile matches nothing.
    pub fn find_by_qualified_name(&self, pattern: &str) -> Vec<Node> {
        let Some(regex) = pattern_regex(pattern) else {
            return Vec::new();
        };
        KINDS
            .iter()
            .flat_map(|&kind| self.reader.nodes_by_kind(kind))
            .filter(|n| regex.is_match(&n.qualified_name))
            .collect()
    }
}
