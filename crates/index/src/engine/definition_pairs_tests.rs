// codechi:test rit
use std::collections::{BTreeSet, HashMap};

use ::shared::{Node, NodeKind};
use ::store::{NameSubstringMatch, NameSubstringOptions, NodeReads, StoreError};

use super::definition_pairs::definition_pairs;
use super::engine_test_support::node;

struct NodeOnly(HashMap<String, Vec<Node>>);

impl NodeReads for NodeOnly {
    fn node_by_id(&self, _: &str) -> Result<Option<Node>, StoreError> {
        unimplemented!()
    }
    fn nodes_by_ids(&self, _: &[&str]) -> Result<Vec<Node>, StoreError> {
        unimplemented!()
    }
    fn nodes_by_file(&self, path: &str) -> Result<Vec<Node>, StoreError> {
        Ok(self.0.get(path).cloned().unwrap_or_default())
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

#[test]
fn layered_read_definition_pairs_are_distinct_per_file() {
    let fake = NodeOnly(HashMap::from([
        (
            "a.rs".into(),
            vec![
                node("a1", "a.rs", "same", 1),
                node("a2", "a.rs", "same", 2),
                node("a3", "a.rs", "other", 3),
            ],
        ),
        ("b.rs".into(), vec![node("b1", "b.rs", "same", 1)]),
    ]));
    let reader: &dyn NodeReads = &fake;
    let paths = ["a.rs".into(), "b.rs".into(), "empty.rs".into()];
    assert_eq!(
        definition_pairs(reader, &paths).unwrap(),
        BTreeSet::from([
            ("a.rs".into(), "other".into()),
            ("a.rs".into(), "same".into()),
            ("b.rs".into(), "same".into()),
        ])
    );
}
