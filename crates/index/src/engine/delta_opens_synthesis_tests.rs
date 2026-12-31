// codechi:test rit
use ::shared::{Language, Node, NodeKind};
use ::store::{
    NameSubstringMatch, NameSubstringOptions, NodeReads, StoreError, TopLevelSignatureReads,
};

use super::delta_opens_synthesis::delta_opens_synthesis;
use super::engine_test_support::node;

/// The changed files' nodes and the project's top-level signatures.
struct Canned {
    nodes: Vec<Node>,
    signatures: Vec<String>,
}

impl NodeReads for Canned {
    fn node_by_id(&self, _: &str) -> Result<Option<Node>, StoreError> {
        unimplemented!()
    }
    fn nodes_by_ids(&self, _: &[&str]) -> Result<Vec<Node>, StoreError> {
        unimplemented!()
    }
    fn nodes_by_file(&self, path: &str) -> Result<Vec<Node>, StoreError> {
        Ok(self
            .nodes
            .iter()
            .filter(|n| n.file_path == path)
            .cloned()
            .collect())
    }
    fn nodes_by_name(&self, _: &str) -> Result<Vec<Node>, StoreError> {
        unimplemented!()
    }
    fn nodes_by_qualified_name(&self, _: &str) -> Result<Vec<Node>, StoreError> {
        unimplemented!()
    }
    fn nodes_by_lower_name(&self, _: &str) -> Result<Vec<Node>, StoreError> {
        unimplemented!()
    }
    fn nodes_by_kind(&self, _: NodeKind) -> Result<Vec<Node>, StoreError> {
        unimplemented!()
    }
    fn nodes_by_name_prefix(&self, _: &str, _: usize) -> Result<Vec<Node>, StoreError> {
        unimplemented!()
    }
    fn nodes_by_name_substring(
        &self,
        _: &str,
        _: &NameSubstringOptions,
    ) -> Result<Vec<NameSubstringMatch>, StoreError> {
        unimplemented!()
    }
}

impl TopLevelSignatureReads for Canned {
    fn top_level_signatures_mentioning(
        &self,
        _: &[NodeKind],
        _: &[Language],
        names: &[&str],
    ) -> Result<Vec<String>, StoreError> {
        Ok(self
            .signatures
            .iter()
            .filter(|s| names.iter().any(|n| s.contains(n)))
            .cloned()
            .collect())
    }
}

fn of(file: &str, name: &str, kind: NodeKind, language: Language) -> Node {
    Node {
        kind,
        language,
        ..node(name, file, name, 1)
    }
}

#[test]
fn delta_opens_synthesis_for_jsx_candidates_and_aliased_names() {
    let team = of("team.tsx", "Team", NodeKind::Component, Language::Tsx);
    let join = of("fns.ts", "join", NodeKind::Function, Language::Typescript);
    let rows: [(&str, Vec<Node>, &[&str], &[&str], bool); 5] = [
        ("empty delta", vec![team.clone()], &[], &[], false),
        (
            "tsx component in delta",
            vec![team.clone()],
            &["Team"],
            &[],
            true,
        ),
        (
            "function a const aliases",
            vec![join.clone()],
            &["join"],
            &["= fns.join"],
            true,
        ),
        (
            "function nothing aliases",
            vec![join.clone()],
            &["join"],
            &["= fns.joined"],
            false,
        ),
        (
            "component not in delta",
            vec![team, join],
            &["join"],
            &[],
            false,
        ),
    ];
    for (case, nodes, delta, signatures, expected) in rows {
        let store = Canned {
            nodes,
            signatures: signatures.iter().map(|s| s.to_string()).collect(),
        };
        let changed = ["team.tsx".to_string(), "fns.ts".to_string()];
        let delta: Vec<String> = delta.iter().map(|d| d.to_string()).collect();
        assert_eq!(
            delta_opens_synthesis(&store, &changed, &delta).unwrap(),
            expected,
            "{case}"
        );
    }
}
