//! Separate bounded definition and callable substring batches, preserving fork scan-order ties.
use tool_protocol::ProjectHandle;
use search_api::SearchResult;
use shared_model::NodeKind;
use graph_data::NameSubstringOptions;
pub(super) fn context_substring_matches(
    project: &dyn ProjectHandle,
    word: &str,
    exclude_prefix: bool,
) -> Result<Vec<SearchResult>, String> {
    let mut all = Vec::new();
    for kinds in [
        vec![
            NodeKind::Class,
            NodeKind::Interface,
            NodeKind::Struct,
            NodeKind::Union,
            NodeKind::Trait,
            NodeKind::Protocol,
            NodeKind::Enum,
            NodeKind::TypeAlias,
        ],
        vec![NodeKind::Function, NodeKind::Method, NodeKind::Component],
    ] {
        let options = NameSubstringOptions { kinds, limit: 200, exclude_prefix, ..Default::default() };
        all.extend(
            project
                .graph()
                .nodes_by_name_substring(word, &options)
                .map_err(|e| e.to_string())?
                .into_iter()
                .map(|r| SearchResult { node: r.node, score: r.score }),
        );
    }
    Ok(all)
}
