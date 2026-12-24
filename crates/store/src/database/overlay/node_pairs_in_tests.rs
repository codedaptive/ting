// codechi:test zit
mod integration {
    use std::collections::BTreeMap;

    use persistence_kit::TypedValue;

    use super::super::insert_or_ignore::insert_or_ignore;
    use super::super::node_pairs_in::node_pairs_in;
    use crate::database::test_store::writer;
    use crate::{LayeredStore, NodePair};

    fn pair(layer: &str, base: &str) -> NodePair {
        NodePair { layer_node_id: layer.into(), base_node_id: base.into() }
    }

    #[test]
    fn zit_node_pairs_in_reads_by_either_column_across_chunks() {
        let (dir, base) = writer("node-pairs-in");
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        let rows = layer.overlay.rows();
        for (layer_id, base_id) in [("e-new", "e-old"), ("g-new", "g-old")] {
            insert_or_ignore(rows.as_ref(), "layer_node_pairs", BTreeMap::from([
                ("layer_node_id".into(), TypedValue::Text(layer_id.into())),
                ("base_node_id".into(), TypedValue::Text(base_id.into())),
            ])).unwrap();
        }
        let fillers: Vec<String> = (0..30_000).map(|i| format!("f{i:05}")).collect();
        let mut many: Vec<&str> = fillers.iter().map(String::as_str).collect();
        many.extend(["e-new", "g-new"]);
        for (case, column, ids, expected) in [
            ("by layer id", "layer_node_id", vec!["e-new"], vec![pair("e-new", "e-old")]),
            ("by base id", "base_node_id", vec!["g-old"], vec![pair("g-new", "g-old")]),
            ("no pair", "layer_node_id", vec!["e-old"], vec![]),
            ("more than one chunk", "layer_node_id", many, vec![pair("e-new", "e-old"), pair("g-new", "g-old")]),
        ] {
            assert_eq!(node_pairs_in(rows.as_ref(), column, &ids).unwrap(), expected, "{case}");
        }
    }
}
