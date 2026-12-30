// codechi:test zut
use crate::done::overlay::{read_index_state, LayerEntry};

fn layer(folder: &str, revision: Option<&str>, generation: Option<u64>, graph: Option<&str>) -> LayerEntry {
    LayerEntry { folder: folder.into(), revision: revision.map(String::from), generation, graph: graph.map(String::from) }
}

#[test]
fn zut_read_index_state() {
    for (case, text, expected) in [
        ("an own layer over a graph, as 1.2 gives them",
            r#"{"layerBuild":{"state":"built"},"indexState":[{"folder":"/x/wt","revision":"c2","writes":3,"generation":1},{"folder":"main","revision":"c1","writes":1,"graph":"g1"}]}"#,
            Ok(vec![layer("/x/wt", Some("c2"), Some(1), None), layer("main", Some("c1"), None, Some("g1"))])),
        ("a layer that records no revision",
            r#"{"indexState":[{"folder":"/x/wt","revision":null,"writes":0}]}"#,
            Ok(vec![layer("/x/wt", None, None, None)])),
        ("guidance in place of a state",
            r#"{"message":"Ting is building the index"}"#,
            Err("no indexState list".to_string())),
        ("not JSON",
            "Ting is building the index",
            Err("expected value at line 1 column 1".to_string())),
        ("an entry with no folder",
            r#"{"indexState":[{"folder":"/x/wt","revision":"c2","writes":3,"generation":1},{"revision":"c1","writes":1,"graph":"g1"}]}"#,
            Err("indexState entry 1 has no string folder".to_string())),
    ] {
        assert_eq!(read_index_state(text), expected, "{case}");
    }
}
