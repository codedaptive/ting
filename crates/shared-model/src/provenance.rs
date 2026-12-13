//! `Provenance`: how an edge was created.

string_enum! {
    /// The source of an edge: the parser, a SCIP index, or a heuristic.
    pub enum Provenance {
        TreeSitter => "tree-sitter",
        Scip => "scip",
        Heuristic => "heuristic",
    }
}
