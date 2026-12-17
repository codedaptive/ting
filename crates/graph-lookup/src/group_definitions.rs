//! `group_definitions`: one group per definition, optionally narrowed to a file.

use ::shared_model::Node;

use super::definition_groups::DefinitionGroups;

/// Group `nodes` by (file path, qualified name). A non-empty `file_filter` (a leading `./` ignored) keeps the
/// nodes whose path is it or ends with it; when none does, all are kept and `filtered_out` says so.
pub fn group_definitions(nodes: &[Node], file_filter: Option<&str>) -> DefinitionGroups {
    let mut pool: Vec<&Node> = nodes.iter().collect();
    let mut filtered_out = false;
    if let Some(filter) = file_filter.filter(|f| !f.is_empty()) {
        let wanted = filter.strip_prefix("./").unwrap_or(filter);
        let narrowed: Vec<&Node> = pool
            .iter()
            .copied()
            .filter(|n| n.file_path == wanted || n.file_path.ends_with(wanted))
            .collect();
        if narrowed.is_empty() {
            filtered_out = true;
        } else {
            pool = narrowed;
        }
    }
    let mut keys: Vec<(&str, &str)> = Vec::new();
    let mut groups: Vec<Vec<Node>> = Vec::new();
    for n in pool {
        let key = (n.file_path.as_str(), n.qualified_name.as_str());
        match keys.iter().position(|k| *k == key) {
            Some(at) => groups[at].push(n.clone()),
            None => {
                keys.push(key);
                groups.push(vec![n.clone()]);
            }
        }
    }
    DefinitionGroups {
        groups,
        filtered_out,
    }
}
