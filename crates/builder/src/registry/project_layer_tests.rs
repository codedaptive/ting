// codechi:test zit
use super::{ProjectKind, ProjectLayer};

#[test]
fn zut_layer_json_shape_both_ways() {
    let layer = ProjectLayer { root: "/r".into(), kind: ProjectKind::Overlay, base: "/b".into() };
    let json = r#"{"root":"/r","kind":"overlay","base":"/b"}"#;
    assert_eq!(serde_json::to_string(&layer).unwrap(), json, "serializes");
    assert_eq!(serde_json::from_str::<ProjectLayer>(json).unwrap(), layer, "deserializes");
}
