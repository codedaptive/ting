use crate::DominantFileResult;
use fts_tokens::fts_tokens;
use shared_files::{is_generated_file, is_test_file};
use shared_model::Node;

/// Exclude tests, examples and generated files from dominant-file ranking.
pub fn useful_file(path: &str, generated: bool) -> bool {
    !generated
        && !is_test_file(path)
        && !path.rsplit('/').skip(1).any(|dir| dir.eq_ignore_ascii_case("__test__"))
        && !is_generated_file(path)
}

/// Take the two highest useful counts. Only the winner needs at least twenty internal edges.
pub fn dominant_file<'a>(ranked: impl IntoIterator<Item = (&'a str, usize)>) -> Option<DominantFileResult> {
    let mut ranked = ranked.into_iter();
    let (path, edge_count) = ranked.next().filter(|(_, count)| *count >= 20)?;
    Some(DominantFileResult {
        file_path: path.into(),
        edge_count,
        next_edge_count: ranked.next().map_or(0, |(_, count)| count),
    })
}

/// The FTS5 `unicode61` tokens of the node's `nodes_fts` columns in the fork's order (`id`, `name`,
/// `qualified_name`, `docstring`, `signature`; a missing docstring or signature has none), concatenated. Each
/// column is tokenized on its own, as FTS5 does, so a token never runs across two columns and the count is FTS5's
/// row size. The store's BM25 counts (`search_lengths`, `search_terms`) are built from these.
pub fn node_search_tokens(node: &Node) -> Vec<String> {
    let columns = [
        node.id.as_str(),
        node.name.as_str(),
        node.qualified_name.as_str(),
        node.docstring.as_deref().unwrap_or(""),
        node.signature.as_deref().unwrap_or(""),
    ];
    columns.iter().flat_map(|column| fts_tokens(column).into_iter().map(|token| token.text)).collect()
}
