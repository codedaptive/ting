/// Port of grep-core.ts `GrepGroup`: one group of hits, with a `None` symbol for hits given no enclosing symbol.
/// Plain data; its JSON is written by `grep_result_json`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GrepGroup {
    pub symbol: Option<GrepSymbolRef>,
    pub path: String,
    pub in_degree: usize,
    pub hits: Vec<GrepHit>,
    pub questionable_in_degree: Option<usize>,
    pub stale: bool,
}

/// Port of grep-core.ts `GrepHit`: one matching line. Plain data; its JSON is written by `grep_result_json`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GrepHit {
    pub line: u32,
    pub text: String,
    /// The lone high surrogate the fork's `slice(0, 160)` keeps when the cut splits a pair: written as
    /// `\udxxx` by `grep_result_json` and as U+FFFD by `format_grep_result`.
    pub cut_surrogate: Option<u16>,
}

/// Port of grep-core.ts `GrepSymbolRef`: the symbol enclosing a group's hits. Plain data; its JSON is written
/// by `grep_result_json`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GrepSymbolRef {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub path: String,
    pub span: String,
}
