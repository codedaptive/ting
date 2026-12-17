use tool_protocol::ProjectHandle;
use crate::is_seed_test_path;
use shared_model::{Node, NodeKind};
use graph_data::NameSubstringOptions;
use tool_support_focus::in_focus;

pub(crate) fn explore_seed_substrings(
    project: &dyn ProjectHandle,
    token: &str,
    prefixes: Option<&[String]>,
) -> Result<Vec<Node>, String> {
    let options = NameSubstringOptions {
        kinds: vec![
            NodeKind::Function,
            NodeKind::Method,
            NodeKind::Component,
            NodeKind::Variable,
            NodeKind::Constant,
        ],
        limit: 60,
        ..Default::default()
    };
    let needle = token.to_lowercase();
    let mut candidates: Vec<Node> = project
        .graph()
        .nodes_by_name_substring(&token, &options)
        .map_err(|e| e.to_string())?
        .into_iter()
        .map(|r| r.node)
        .filter(|n| !is_seed_test_path(&n.file_path) && in_focus(&n.file_path, prefixes))
        .filter(|n| {
            n.name.to_lowercase().find(&needle).is_some_and(|i| {
                if i == 0 {
                    n.name.len() > token.len()
                } else {
                    n.name.as_bytes().get(i).is_some_and(u8::is_ascii_uppercase)
                }
            })
        })
        .collect();
    candidates.sort_by_key(|n| ::search_text::js_length(&n.name));
    candidates.truncate(3);
    Ok(candidates)
}
