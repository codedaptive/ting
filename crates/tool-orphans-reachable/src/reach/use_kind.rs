//! `use_kind`: the `kind` of one `by` entry of a reach answer (server spec rule 60).

/// `test` when the use is by a test (`by_test`: the using symbol is a test by rule 58, or the use is at file level in
/// a test file); otherwise `call` for a `calls` or `instantiates` edge and `reference` for any other edge.
pub fn use_kind(edge_kind: &str, by_test: bool) -> &'static str {
    match (by_test, edge_kind) {
        (true, _) => "test",
        (false, "calls" | "instantiates") => "call",
        (false, _) => "reference",
    }
}
