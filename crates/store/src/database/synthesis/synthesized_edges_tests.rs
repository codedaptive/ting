// codechi:test rit
mod integration {
    use std::collections::BTreeSet;

    use ::shared::{Edge, EdgeKind};
    use persistence_kit::TypedValue;
    use serde_json::json;

    use super::super::synthesized_edges::synthesized_edges;
    use crate::database::test_store::{edge, writer};
    use crate::database::StoreBatch;

    fn marked(target: &str, line: u32, metadata: serde_json::Value) -> Edge {
        let mut value = edge("s", target, EdgeKind::Calls, Some(line));
        value.metadata = Some(metadata.as_object().unwrap().clone());
        value
    }

    #[test]
    fn zit_returns_exactly_the_synthesized_edges_with_the_requested_columns() {
        let (_dir, store) = writer("synthesized-edges");
        let edges = [
            marked("string", 1, json!({"synthesizedBy":"interface-impl"})),
            marked("false", 2, json!({"synthesizedBy":false})),
            marked("null", 3, json!({"synthesizedBy":null})),
            marked("nested", 4, json!({"other":{"synthesizedBy":"x"}})),
            edge("s", "none", EdgeKind::Calls, Some(5)),
        ];
        store.write_batch(&StoreBatch { edges: &edges, ..StoreBatch::default() }).unwrap();
        let rows = store.rows();
        let found = synthesized_edges(rows.as_ref(), &["target", "metadata"]).unwrap();
        assert_eq!(found.len(), 2);
        let targets: BTreeSet<&str> = found
            .iter()
            .map(|row| match row.get("target") {
                Some(TypedValue::Text(target)) => target.as_str(),
                other => panic!("target {other:?}"),
            })
            .collect();
        assert_eq!(targets, BTreeSet::from(["false", "string"]));
        for row in &found {
            assert_eq!(row.values.keys().map(String::as_str).collect::<Vec<_>>(), ["metadata", "target"]);
        }
    }
}
