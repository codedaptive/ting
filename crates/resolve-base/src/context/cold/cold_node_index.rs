use ::shared::{Language, Node, NodeKind};
use std::collections::HashMap;
use std::hash::Hash;
use std::sync::Arc;

pub(super) struct ColdNodeIndex {
    pub(super) nodes_by_id: HashMap<String, Node>,
    pub(super) nodes_in_file: HashMap<String, Arc<[Node]>>,
    pub(super) nodes_by_name: HashMap<String, Arc<[Node]>>,
    pub(super) nodes_by_lower_name: HashMap<String, Arc<[Node]>>,
    pub(super) nodes_by_qualified_name: HashMap<String, Arc<[Node]>>,
    pub(super) nodes_by_language_and_kind: HashMap<(Language, NodeKind), Arc<[Node]>>,
}

fn freeze<K: Eq + Hash>(buckets: HashMap<K, Vec<Node>>) -> HashMap<K, Arc<[Node]>> {
    buckets
        .into_iter()
        .map(|(key, nodes)| (key, nodes.into()))
        .collect()
}

impl ColdNodeIndex {
    pub(super) fn new(nodes: Vec<Node>, file_count: usize) -> Self {
        let mut nodes_by_id: HashMap<String, Node> = HashMap::with_capacity(nodes.len());
        let mut in_file_map: HashMap<String, Vec<Node>> = HashMap::with_capacity(file_count);
        let mut by_name_map: HashMap<String, Vec<Node>> = HashMap::with_capacity(nodes.len() / 2);
        let mut by_lower_map: HashMap<String, Vec<Node>> = HashMap::with_capacity(nodes.len() / 2);
        let mut by_qname_map: HashMap<String, Vec<Node>> = HashMap::with_capacity(nodes.len());
        let mut by_lang_kind_map: HashMap<(Language, NodeKind), Vec<Node>> = HashMap::new();

        for node in nodes {
            nodes_by_id.insert(node.id.clone(), node.clone());
            in_file_map
                .entry(node.file_path.clone())
                .or_default()
                .push(node.clone());
            by_name_map
                .entry(node.name.clone())
                .or_default()
                .push(node.clone());
            by_lower_map
                .entry(node.name.to_ascii_lowercase())
                .or_default()
                .push(node.clone());
            by_qname_map
                .entry(node.qualified_name.clone())
                .or_default()
                .push(node.clone());
            by_lang_kind_map
                .entry((node.language, node.kind))
                .or_default()
                .push(node);
        }
        Self {
            nodes_by_id,
            nodes_in_file: freeze(in_file_map),
            nodes_by_name: freeze(by_name_map),
            nodes_by_lower_name: freeze(by_lower_map),
            nodes_by_qualified_name: freeze(by_qname_map),
            nodes_by_language_and_kind: freeze(by_lang_kind_map),
        }
    }
}
