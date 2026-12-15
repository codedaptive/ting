//! The node's FTS5 columns in the shared scorer/probe order: id, name, qualified name, docstring, signature.

use ::fts_tokens::fts_tokens;
use ::fts_tokens::FtsToken;
use ::shared_model::Node;

/// Tokenize each column in weight order, keeping empty optional columns in place.
pub fn node_fts_columns(node: &Node) -> Vec<Vec<FtsToken>> {
    [
        node.id.as_str(),
        node.name.as_str(),
        node.qualified_name.as_str(),
        node.docstring.as_deref().unwrap_or(""),
        node.signature.as_deref().unwrap_or(""),
    ]
    .iter()
    .map(|column| fts_tokens(column))
    .collect()
}
