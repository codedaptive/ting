//! Separate bounded definition and callable substring batches, preserving fork scan-order ties.
use search::search::rank::SearchResult;
use shared::NodeKind;
use store::NameSubstringOptions;
use tool_support_project::IndexedProject;
pub(super) fn context_substring_matches(
    project: &IndexedProject,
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
                .store()
                .nodes_by_name_substring(word, &options)
                .map_err(|e| e.to_string())?
                .into_iter()
                .map(|r| SearchResult { node: r.node, score: r.score }),
        );
    }
    Ok(all)
}
