use super::NodeReads;
use crate::database::base::store_error::StoreError;
use crate::database::explore::{NameSubstringMatch, NameSubstringOptions};
use crate::database::test_store::node;
use ::shared::Language::{Objc, Swift, Typescript};
use ::shared::NodeKind::{Class, Method};
use ::shared::{Node, NodeKind};

struct UnsortedReads;

impl NodeReads for UnsortedReads {
    fn nodes_by_kind(&self, kind: NodeKind) -> Result<Vec<Node>, StoreError> {
        Ok([
            ("b", "a.m", 9, Objc, Class),
            ("c", "a.m", 1, Objc, Class),
            ("method", "a.m", 2, Objc, Method),
            ("a", "a.m", 9, Objc, Class),
            ("swift", "c.swift", 1, Swift, Class),
            ("d", "B.m", 50, Objc, Class),
        ]
        .into_iter()
        .filter(|row| row.4 == kind)
        .map(|(id, file, line, language, kind)| Node {
            language,
            kind,
            ..node(id, id, file, line)
        })
        .collect())
    }

    fn node_by_id(&self, _: &str) -> Result<Option<Node>, StoreError> {
        unimplemented!()
    }

    fn nodes_by_ids(&self, _: &[&str]) -> Result<Vec<Node>, StoreError> {
        unimplemented!()
    }

    fn nodes_by_file(&self, _: &str) -> Result<Vec<Node>, StoreError> {
        unimplemented!()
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
fn nodes_by_language_and_kind_filters_and_orders_by_file_line_id() {
    for (language, kind, expected) in [
        (Objc, Class, vec!["d", "c", "a", "b"]),
        (Objc, Method, vec!["method"]),
        (Typescript, Class, vec![]),
    ] {
        let ids = UnsortedReads
            .nodes_by_language_and_kind(language, kind)
            .unwrap()
            .into_iter()
            .map(|node| node.id)
            .collect::<Vec<_>>();
        assert_eq!(ids, expected, "{language:?} {kind:?}");
    }
}
