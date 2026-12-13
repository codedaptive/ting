use shared_model::EdgeKind;
use shared_model::Language;
use shared_model::Node;
use shared_model::NodeKind;

impl Default for NameSubstringOptions {
    fn default() -> Self {
        Self { kinds: Vec::new(), languages: Vec::new(), limit: 30, exclude_prefix: false }
    }
}

/// A name-substring hit. The LIKE read returns every score as 1.0, without tools-side ranking.
#[derive(Clone, Debug, PartialEq)]
pub struct NameSubstringMatch {
    pub node: Node,
    pub score: f64,
}

/// Empty filter lists do not constrain the scan; kinds are ORed, languages are ORed, and both families are ANDed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NameSubstringOptions {
    pub kinds: Vec<NodeKind>,
    pub languages: Vec<Language>,
    /// SQLite LIMIT: 0 returns nothing, any negative value means no limit. Defaults to 30.
    pub limit: i64,
    /// Also require `name NOT LIKE substring + '%'`; wildcard semantics are retained here too.
    pub exclude_prefix: bool,
}

/// The edges table's unique key `(source, target, kind, line, col)`: the identity an edge keeps across layers, where
/// a row id names a row in one database only. On the overlay write handle a layered edge id names an edge, and the
/// handle turns it into its key. An absent `line` or `col` matches the row stored with `ABSENT_COORDINATE`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct EdgeKey {
    pub source: String,
    pub target: String,
    pub kind: EdgeKind,
    pub line: Option<u32>,
    pub col: Option<u32>,
}
