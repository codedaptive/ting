use ::fts_tokens::fts_tokens;
use ::shared::Node;

pub fn node_search_tokens(node: &Node) -> Vec<String> {
    let columns = [
        node.id.as_str(),
        node.name.as_str(),
        node.qualified_name.as_str(),
        node.docstring.as_deref().unwrap_or(""),
        node.signature.as_deref().unwrap_or(""),
    ];
    columns
        .iter()
        .flat_map(|column| fts_tokens(column).into_iter().map(|token| token.text))
        .collect()
}
