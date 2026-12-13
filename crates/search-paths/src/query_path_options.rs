//! `QueryPathOptions`: the options of `extract_query_paths` (the fork's `opts`).

/// Limits and the two caller-injected lookups. The lookups keep `extract_query_paths` free of file system and
/// index access; each must not fail (the caller absorbs errors and answers false or nothing).
#[derive(Clone, Copy, Default)]
pub struct QueryPathOptions<'a> {
    /// Files pinned at most (default 8, at least 1).
    pub max_pins: Option<usize>,
    /// Files one span may pin before it counts as ambiguous (default 3, at least 1).
    pub max_matches_per_span: Option<usize>,
    /// Does this repo-relative span name a real file? The only way to tell a dotless path the index does not hold
    /// (`scripts/deploy`) from slashed prose (`and/or`).
    pub exists_on_disk: Option<&'a dyn Fn(&str) -> bool>,
    /// Which indexed files define a symbol spelled like this query token? Asked only when a span matches several
    /// files: the matches defining a symbol the query names are pinned, the rest set aside.
    pub symbol_files: Option<&'a dyn Fn(&str) -> Vec<String>>,
}
