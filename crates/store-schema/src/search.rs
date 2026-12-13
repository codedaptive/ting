use persistence_kit::ColumnDeclaration as Col;
use persistence_kit::TableDeclaration;

/// One row per (word segment, symbol name): each segment `split_identifier_segments` gives for a segmentable node's
/// name, so a prose word finds the names it is part of. The primary key `(segment, name)` keeps a pair once and
/// serves the lookup by segment. It is the fork's table (schema.sql:159) without `WITHOUT ROWID`, which a Kit
/// declaration cannot express, and the Kit is used unchanged; the columns and the key are the same.
pub(super) fn name_segment_vocab_table() -> TableDeclaration {
    TableDeclaration::new(
        "name_segment_vocab",
        vec![Col::text("segment"), Col::text("name")],
        vec!["segment".into(), "name".into()],
    )
}

/// One row per live node, keyed by its id: `length` is how many FTS5 `unicode61` tokens the node's search columns
/// hold, repeats included (`node_search_tokens(node).len()`), the node's BM25 document length. `file_path` is the
/// node's, so a file's rows are deleted with it and a layer's shadowed files can be counted out.
pub(super) fn search_lengths_table() -> TableDeclaration {
    TableDeclaration::new(
        "search_lengths",
        vec![Col::text("node_id"), Col::text("file_path"), Col::int("length")],
        vec!["node_id".into()],
    )
}

/// One row per distinct token of a live node, keyed by `(node_id, term)`: the rows a term's or a prefix's document
/// frequency counts. `file_path` is the node's, as in `search_lengths`.
pub(super) fn search_terms_table() -> TableDeclaration {
    TableDeclaration::new(
        "search_terms",
        vec![Col::text("node_id"), Col::text("term"), Col::text("file_path")],
        vec!["node_id".into(), "term".into()],
    )
}
