// codechi:test rit
use super::project_ensure_outcome_from_sync::project_ensure_outcome_from_sync;
use super::ProjectEnsureOutcome;
use ::builder::EnsureOutcome;
use std::ffi::OsStr;
use std::path::PathBuf;

#[test]
fn ready_building_and_failed_preserve_sync_paths_and_messages() {
    let raw = "/not-on-disk/alias/../root";
    assert_eq!(
        project_ensure_outcome_from_sync(EnsureOutcome::Ready { root: raw.into() }),
        ProjectEnsureOutcome::Ready { root: PathBuf::from(raw) }
    );
    assert_eq!(
        project_ensure_outcome_from_sync(EnsureOutcome::Building { root: raw.into() }),
        ProjectEnsureOutcome::Building { root: PathBuf::from(raw) }
    );
    assert_eq!(
        project_ensure_outcome_from_sync(EnsureOutcome::Failed { message: "/gone/base is gone".into() }),
        ProjectEnsureOutcome::Failed { message: "/gone/base is gone".into() }
    );
}

#[test]
fn bare_sync_none_supplies_neither_metadata_field() {
    assert_eq!(
        project_ensure_outcome_from_sync(serde_json::from_str::<EnsureOutcome>(r#"{"kind":"none"}"#).unwrap()),
        ProjectEnsureOutcome::None { worktree: None, unbuilt: None }
    );
}

#[test]
fn sync_none_preserves_worktree_without_unbuilt() {
    let raw = "/not-on-disk//alias/../worktree/./";
    let ProjectEnsureOutcome::None { worktree, unbuilt } =
        project_ensure_outcome_from_sync(EnsureOutcome::NoIndex {
            worktree: Some(raw.into()),
            unbuilt: None,
        })
    else { panic!("expected none") };
    assert_eq!(worktree.as_ref().map(|root| root.as_os_str()), Some(OsStr::new(raw)));
    assert_eq!(unbuilt, None);
}

#[test]
fn sync_none_preserves_failed_root_without_unsafe_reason() {
    let raw = "/not-on-disk//alias/../failed/./";
    let ProjectEnsureOutcome::None { worktree, unbuilt } =
        project_ensure_outcome_from_sync(EnsureOutcome::NoIndex {
            worktree: None,
            unbuilt: Some(::builder::UnbuiltDirectory { root: raw.into(), unsafe_reason: None }),
        })
    else { panic!("expected none") };
    assert_eq!(unbuilt.as_ref().map(|note| note.root.as_os_str()), Some(OsStr::new(raw)));
    assert_eq!(worktree, None);
    assert_eq!(unbuilt.unwrap().unsafe_reason, None);
}

#[test]
fn sync_none_preserves_unbuilt_unsafe_reason_verbatim() {
    let raw = "/not-on-disk//alias/../unsafe/./";
    let reason = "  arbitrary refusal: home?\nnot a closed enum — keep this text  ";
    let ProjectEnsureOutcome::None { worktree, unbuilt } =
        project_ensure_outcome_from_sync(EnsureOutcome::NoIndex {
            worktree: None,
            unbuilt: Some(::builder::UnbuiltDirectory {
                root: raw.into(), unsafe_reason: Some(reason.into()),
            }),
        })
    else { panic!("expected none") };
    assert_eq!(unbuilt.as_ref().and_then(|note| note.unsafe_reason.as_deref()), Some(reason));
    assert_eq!(unbuilt.unwrap().root.as_os_str(), OsStr::new(raw));
    assert_eq!(worktree, None);
}

#[test]
fn sync_none_preserves_both_notes_independently() {
    let worktree_raw = "/not-on-disk//alias/../worktree/./";
    let unbuilt_raw = "/different-root//alias/../unbuilt/./";
    let reason = "another free-text reason";
    let ProjectEnsureOutcome::None { worktree, unbuilt } =
        project_ensure_outcome_from_sync(EnsureOutcome::NoIndex {
            worktree: Some(worktree_raw.into()),
            unbuilt: Some(::builder::UnbuiltDirectory {
                root: unbuilt_raw.into(), unsafe_reason: Some(reason.into()),
            }),
        })
    else { panic!("expected none") };
    assert_eq!(worktree.as_ref().map(|root| root.as_os_str()), Some(OsStr::new(worktree_raw)));
    assert_eq!(unbuilt.as_ref().map(|note| note.root.as_os_str()), Some(OsStr::new(unbuilt_raw)));
    assert_eq!(unbuilt.unwrap().unsafe_reason.as_deref(), Some(reason));
}
