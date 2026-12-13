//! `FORK_BM25_WEIGHTS`: the column weights the fork passes to bm25() (queries.ts searchNodesFTS).

/// `bm25(nodes_fts, 0, 20, 5, 1, 2)`, in `nodes_fts`'s column order (schema.sql): id 0, name 20, qualified_name 5,
/// docstring 1, signature 2. The id column matches but scores nothing; the name dominates so a name hit outranks
/// a mention in a long docstring.
pub const FORK_BM25_WEIGHTS: [f64; 5] = [0.0, 20.0, 5.0, 1.0, 2.0];
