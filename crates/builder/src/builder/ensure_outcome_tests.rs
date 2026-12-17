// codechi:test zit
use super::{EnsureOutcome, UnbuiltDirectory};

#[test]
fn none_metadata_is_constructible_through_the_public_types() {
    let outcome = EnsureOutcome::NoIndex {
        worktree: None,
        unbuilt: Some(UnbuiltDirectory { root: "/p".into(), unsafe_reason: None }),
    };
    assert_eq!(serde_json::to_value(outcome).unwrap(), serde_json::json!({"kind": "none", "unbuilt": {"root": "/p"}}));
}

#[test]
fn outcomes_are_written_by_the_forks_kinds() {
    let json = |outcome: EnsureOutcome| serde_json::to_string(&outcome).unwrap();
    assert_eq!(json(EnsureOutcome::Ready { root: "/p".into() }), r#"{"kind":"ready","root":"/p"}"#);
    assert_eq!(json(EnsureOutcome::Building { root: "/p".into() }), r#"{"kind":"building","root":"/p"}"#);
    assert_eq!(json(EnsureOutcome::NoIndex { worktree: None, unbuilt: None }), r#"{"kind":"none"}"#);
    assert_eq!(serde_json::from_str::<EnsureOutcome>(r#"{"kind":"none"}"#).unwrap(), EnsureOutcome::NoIndex { worktree: None, unbuilt: None });
}

#[test]
fn none_metadata_round_trips_with_the_forks_optional_fields() {
    for wire in [
        serde_json::json!({"kind": "none", "worktree": "/p/worktree"}),
        serde_json::json!({"kind": "none", "unbuilt": {"root": "/p"}}),
        serde_json::json!({"kind": "none", "unbuilt": {"root": "/p", "unsafe": "your home directory"}}),
        serde_json::json!({"kind": "none", "unbuilt": {"root": "/p", "unsafe": "a refusal reason with\nUnicode: 家"}}),
        serde_json::json!({"kind": "none", "worktree": "/p/w", "unbuilt": {"root": "/p", "unsafe": "a filesystem root"}}),
    ] {
        let outcome: EnsureOutcome = serde_json::from_value(wire.clone()).unwrap();
        assert_eq!(serde_json::to_value(outcome).unwrap(), wire, "none metadata must not be discarded");
    }
}

#[test]
fn none_without_metadata_stays_bare_and_null_optionals_are_omitted() {
    for wire in [
        serde_json::json!({"kind": "none"}),
        serde_json::json!({"kind": "none", "worktree": null, "unbuilt": null}),
    ] {
        let outcome: EnsureOutcome = serde_json::from_value(wire).unwrap();
        assert_eq!(serde_json::to_value(outcome).unwrap(), serde_json::json!({"kind": "none"}));
    }
}

#[test]
fn none_with_unbuilt_requires_a_root_and_string_metadata() {
    for wire in [
        serde_json::json!({"kind": "none", "unbuilt": {"unsafe": "your home directory"}}),
        serde_json::json!({"kind": "none", "unbuilt": {"root": 17}}),
        serde_json::json!({"kind": "none", "unbuilt": {"root": "/p", "unsafe": true}}),
        serde_json::json!({"kind": "none", "worktree": 17}),
    ] {
        assert!(serde_json::from_value::<EnsureOutcome>(wire.clone()).is_err(), "invalid metadata: {wire}");
    }
}
