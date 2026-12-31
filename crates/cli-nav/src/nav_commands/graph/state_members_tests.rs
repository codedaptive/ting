// codechi:test rit
//! The state members a graph answer's JSON ends with: `completeness` only when given, `indexState`,
//! and `staleFiles` only when some used file is stale (SPEC-ting-server rules 45 and 53).

use super::state_members;
use ::store::{IndexCompletion, LayerId, LayerState};
use ::tool_support::completeness::{Completeness, CompletenessReason, ReasonKind};
use serde_json::{json, Value};

#[test]
fn zut_state_members() {
    let states = [LayerState {
        layer: LayerId::new("/repo/.ccting/ccting.db"),
        recorded_revision: Some("abc".into()),
        writes: 3,
        completion: IndexCompletion::Complete,
        origin: None,
    }];
    let cut = Completeness {
        reasons: vec![CompletenessReason {
            kind: ReasonKind::CutShort,
            detail: "cut short by depth 2".into(),
        }],
        ..Default::default()
    };
    let index = json!([{"folder": "/repo", "revision": "abc", "writes": 3}]);
    let rows = [
        ("no completeness, nothing stale", None, vec![], json!({"indexState": index})),
        (
            "no completeness, stale",
            None,
            vec!["a.ts".to_string()],
            json!({"indexState": index, "staleFiles": ["a.ts"]}),
        ),
        (
            "a completeness, stale",
            Some(&cut),
            vec!["a.ts".to_string(), "b.ts".to_string()],
            json!({
                "completeness": {
                    "complete": false,
                    "reasons": [{"kind": "cut-short", "detail": "cut short by depth 2"}],
                },
                "indexState": index,
                "staleFiles": ["a.ts", "b.ts"],
            }),
        ),
    ];
    for (case, completeness, stale, expected) in rows {
        let members = state_members(completeness, &states, &stale);
        let keys: Vec<&String> = members.keys().collect();
        let expected_keys: Vec<&String> = expected.as_object().unwrap().keys().collect();
        assert_eq!(keys, expected_keys, "{case}: member order");
        assert_eq!(Value::Object(members), expected, "{case}");
    }
}
