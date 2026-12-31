// codechi:test zit
use super::super::rendering::explore_render_fixture_tests::{edge, sym};
use super::flow_edge_marks;
use ::shared::EdgeKind;
use serde_json::json;

#[test]
fn flow_edge_marks_prints_the_marks_the_edge_carries() {
    let source = sym("alpha", 1, 2);
    let mut target = sym("beta", 3, 4);
    target.file_path = "b.ts".into();
    let rows = [
        ("unmarked", None, ""),
        (
            "cross-file exact match",
            Some(json!({"resolvedBy":"exact-match","confidence":0.9})),
            " [name only]",
        ),
    ];
    for (case, metadata, expected) in rows {
        let mut e = edge("alpha", "beta", EdgeKind::Calls);
        e.metadata = metadata.map(|m| serde_json::from_value(m).unwrap());
        assert_eq!(flow_edge_marks(&e, &source, &target), expected, "{case}");
    }
}
