// codechi:test rit
use super::project_ensure_outcome_from_sync::project_ensure_outcome_from_sync;
use super::ProjectEnsureOutcome;
use ::builder::EnsureOutcome;
use serde_json::json;
use std::ffi::OsStr;
use std::path::PathBuf;

#[test]
fn ready_and_building_preserve_the_sync_root_without_resolving_it() {
    let raw = "/not-on-disk/alias/../root";
    assert_eq!(
        project_ensure_outcome_from_sync(EnsureOutcome::Ready { root: raw.into() }),
        ProjectEnsureOutcome::Ready { root: PathBuf::from(raw) }
    );
    assert_eq!(
        project_ensure_outcome_from_sync(EnsureOutcome::Building { root: raw.into() }),
        ProjectEnsureOutcome::Building { root: PathBuf::from(raw) }
    );
}

#[test]
fn bare_sync_none_supplies_no_unbuilt_directory() {
    assert_eq!(
        project_ensure_outcome_from_sync(serde_json::from_value(json!({"kind": "none"})).unwrap()),
        ProjectEnsureOutcome::None { unbuilt: None }
    );
}

#[test]
fn sync_none_preserves_the_unbuilt_root_and_reason_verbatim() {
    let reason = "  arbitrary refusal: home?\nnot a closed enum — keep this text  ";
    for (case, raw, unsafe_reason) in [
        ("a failed build", "/not-on-disk//alias/../failed/./", None),
        ("a refused folder", "/not-on-disk//alias/../unsafe/./", Some(reason)),
    ] {
        let mut unbuilt = json!({"root": raw});
        if let Some(reason) = unsafe_reason {
            unbuilt["unsafe"] = json!(reason);
        }
        let outcome = serde_json::from_value(json!({"kind": "none", "unbuilt": unbuilt})).unwrap();
        let ProjectEnsureOutcome::None { unbuilt: Some(note) } = project_ensure_outcome_from_sync(outcome) else {
            panic!("{case}: expected an unbuilt directory")
        };
        assert_eq!(note.root.as_os_str(), OsStr::new(raw), "{case}");
        assert_eq!(note.unsafe_reason.as_deref(), unsafe_reason, "{case}");
    }
}
