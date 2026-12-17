// codechi:test zit
use super::declared_instance_confidence::DECLARED_INSTANCE_CONFIDENCE;
use super::is_candidate_edge::is_candidate_edge;
use ::shared::EdgeKind;
use serde_json::{json, Value};

#[test]
fn candidate_edges_follow_fork_vectors() {
    assert_eq!(DECLARED_INSTANCE_CONFIDENCE, 0.9);
    let cases: Vec<(EdgeKind, Value, Option<&str>, Option<&str>, bool)> = vec![
        (
            EdgeKind::Calls,
            json!({"resolvedBy":"exact-match"}),
            Some("a"),
            Some("b"),
            true,
        ),
        (
            EdgeKind::Calls,
            json!({"resolvedBy":"exact-match"}),
            Some("a"),
            Some("a"),
            false,
        ),
        (
            EdgeKind::Calls,
            json!({"resolvedBy":"exact-match"}),
            None,
            Some("a"),
            true,
        ),
        (
            EdgeKind::Calls,
            json!({"resolvedBy":"exact-match"}),
            Some("a"),
            None,
            true,
        ),
        (
            EdgeKind::Calls,
            json!({"resolvedBy":"exact-match"}),
            None,
            None,
            true,
        ),
        (
            EdgeKind::Calls,
            json!({"resolvedBy":"fuzzy"}),
            Some("a"),
            Some("a"),
            true,
        ),
        (
            EdgeKind::Calls,
            json!({"resolvedBy":"instance-method","confidence":0.899}),
            None,
            None,
            true,
        ),
        (
            EdgeKind::Calls,
            json!({"resolvedBy":"instance-method","confidence":0.9}),
            None,
            None,
            false,
        ),
        (
            EdgeKind::Calls,
            json!({"resolvedBy":"instance-method","confidence":1}),
            None,
            None,
            false,
        ),
        (
            EdgeKind::Calls,
            json!({"resolvedBy":"instance-method","confidence":false}),
            None,
            None,
            true,
        ),
        (
            EdgeKind::Calls,
            json!({"resolvedBy":"instance-method","confidence":true}),
            None,
            None,
            false,
        ),
        (
            EdgeKind::Calls,
            json!({"resolvedBy":"instance-method","confidence":"0.5"}),
            None,
            None,
            false,
        ),
        (
            EdgeKind::Calls,
            json!({"resolvedBy":"instance-method","confidence":null}),
            None,
            None,
            false,
        ),
        (
            EdgeKind::Calls,
            json!({"resolvedBy":"instance-method","confidence":{}}),
            None,
            None,
            false,
        ),
        (
            EdgeKind::Calls,
            json!({"resolvedBy":"instance-method"}),
            None,
            None,
            false,
        ),
        (
            EdgeKind::Calls,
            json!({"resolvedBy":"import"}),
            None,
            None,
            false,
        ),
        (EdgeKind::Calls, json!({}), None, None, false),
        (
            EdgeKind::References,
            json!({"resolvedBy":"fuzzy"}),
            None,
            None,
            false,
        ),
        (
            EdgeKind::Imports,
            json!({"resolvedBy":"exact-match"}),
            None,
            None,
            false,
        ),
        (EdgeKind::Calls, Value::Null, None, None, false),
    ];
    for (kind, meta, source, target, expected) in cases {
        assert_eq!(
            is_candidate_edge(kind, meta.as_object(), source, target),
            expected,
            "{kind:?} {meta}"
        );
    }
}
