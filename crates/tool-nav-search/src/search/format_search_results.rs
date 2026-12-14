//! `format_search_results`: the text of a `search` answer.

use search_api::SearchResult;
use ::tool_support::handlers::symbols::line_suffix;

/// The fork's `formatSearchResults`: `**Search Results (<n> found)**`, a blank line, then for each hit its
/// `**<name>** (<kind>)`, its `<path>:<line>`, its signature in backticks when it has one, and a blank line.
pub fn format_search_results(hits: &[SearchResult]) -> String {
    let mut lines = vec![
        format!("**Search Results ({} found)**", hits.len()),
        String::new(),
    ];
    for hit in hits {
        let node = &hit.node;
        lines.push(format!("**{}** ({})", node.name, node.kind));
        lines.push(format!(
            "{}{}",
            node.file_path,
            line_suffix(node.start_line)
        ));
        if let Some(signature) = node.signature.as_deref().filter(|s| !s.is_empty()) {
            lines.push(format!("`{signature}`"));
        }
        lines.push(String::new());
    }
    lines.join("\n")
}
