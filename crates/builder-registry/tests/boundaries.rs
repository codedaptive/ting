use builder_registry::*;
use index_data::ProjectKind;
use ccvcslib::Vcs;
use shared::test_support::TempDir;
use vcs_fake::Repository;
use vcs_steps::Step;
use std::{fs, io, path::Path, time::Duration};

#[test]
fn lock_boundaries() {
    let ten = Duration::from_secs(10);
    for raw in ["", "0", "-1", "1 ", "expired", "4294967296"] {
        assert!(!is_stale_record_lock(raw, ten, 1, &|_| panic!()));
        assert!(is_stale_record_lock(
            raw,
            ten + Duration::from_nanos(1),
            1,
            &|_| panic!()
        ));
    }
    assert!(is_stale_record_lock("1\nwhen", Duration::ZERO, 1, &|_| panic!()));
    assert!(is_stale_record_lock("2", Duration::ZERO, 1, &|_| false));
    assert!(!is_stale_record_lock("2", ten * 2, 1, &|_| true));
    for (ms, next) in [(0, 0), (1, 2), (50, 100), (51, 100), (100, 100)] {
        assert_eq!(next_pause(Duration::from_millis(ms)), Duration::from_millis(next));
    }
}

#[test]
fn paths_and_records() {
    let state = Path::new("state");
    assert_eq!(registry_dir(state), state.join("projects"));
    assert_eq!(record_path(state, ""), state.join("projects/e3b0c44298fc1c14.json"));
    assert_eq!(
        layer_path(state, ""),
        state.join("project-layers/e3b0c44298fc1c14.json")
    );
    let record = merge_record(None, "/repo", &RegisterOptions::default(), "now");
    assert_eq!(record.registered_at, "now");
    assert_eq!(record.flags, 0);
    let text = serde_json::to_string(&record).unwrap();
    assert_eq!(parse_record(&text, "/repo"), Some(record));
    assert_eq!(parse_record(&text, "/other"), None);
    assert_eq!(parse_record("[]", ""), None);
}

#[test]
fn missing_broken_and_pinned_records() {
    let dir = TempDir::new("registry-boundary");
    assert_eq!(registered_project_of(&dir, &dir), None);
    assert_eq!(unpin_project(&dir, &dir).unwrap(), None);
    assert!(!unregister_project(&dir, &dir).unwrap());
    let first = pin_project(&dir, &dir).unwrap();
    assert_eq!(pin_project(&dir, &dir).unwrap(), first);
    assert_eq!(
        settle_project_if_unchanged(&dir, &first, || Ok(RecordSettlement::Keep)).unwrap(),
        SettleOutcome::Kept
    );
    assert!(settle_project_if_unchanged(&dir, &first, || Err(io::Error::other("busy"))).is_err());
    assert_eq!(registered_project_of(&dir, &dir), Some(first.clone()));
    fs::write(record_path(&dir, &first.root), "invalid").unwrap();
    assert_eq!(registered_project_of(&dir, &dir), None);
    assert_eq!(unpin_project(&dir, &dir).unwrap(), None);
    assert_eq!(
        settle_project_if_unchanged(&dir, &first, || panic!()).unwrap(),
        SettleOutcome::Changed
    );
    assert_eq!(pin_project(&dir, &dir).unwrap().flags, PROJECT_FLAG_PINNED);
    assert!(unregister_project(&dir, &dir).unwrap());
}

#[test]
fn invalid_registration_does_not_replace_a_layer() {
    let root = TempDir::new("bad-registration");
    let state = TempDir::new("bad-layer");
    for (kind, base) in [(Some(ProjectKind::Overlay), None), (None, Some("/base".into()))] {
        let opts = RegisterOptions {
            kind,
            base,
            ..Default::default()
        };
        assert_eq!(
            register_project(&state, &root, &opts).unwrap_err().kind(),
            io::ErrorKind::InvalidInput
        );
    }
    let file = layer_path(&state, &root.canonicalize().unwrap().to_string_lossy());
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, "invalid").unwrap();
    assert!(!copy_in_applies(&state, &root));
    assert!(project_layer_of(&state, &root).is_none());
    let opts = RegisterOptions {
        kind: Some(ProjectKind::Index),
        ..Default::default()
    };
    assert!(register_project(&state, &root, &opts).is_err());
    register_project(&state, &root, &RegisterOptions::default()).unwrap();
    assert_eq!(fs::read_to_string(file).unwrap(), "invalid");
}

#[test]
fn checked_bases() {
    let root = TempDir::new("root");
    let state = TempDir::new("registry");
    let base = TempDir::new("base");
    let options = |base: &Path| RegisterOptions {
        base: Some(base.to_string_lossy().into_owned()),
        kind: Some(ProjectKind::Index),
        ..Default::default()
    };
    let vcs = Repository::default();
    vcs.make_repository(&root).unwrap();
    vcs.apply(&root, Step::Link(&base)).unwrap();
    for invalid in [root.as_path(), &root.join("missing")] {
        let err = register_project_over(&state, &root, &options(invalid), &vcs).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::InvalidInput);
    }
    assert!(register_project_over(&state, &root, &options(&base), &Repository::default()).is_err());
    register_project_over_with(&state, &root, &options(&base), &vcs, &|_| panic!()).unwrap();
    assert!(register_project_over(&state, &base, &options(&root), &vcs).is_err());
    assert!(registered_project_of(&state, &base).is_none());
}

#[test]
fn sweep_retries_a_failed_release() {
    let dir = TempDir::new("registry-sweep");
    let root = dir.join("missing");
    let rec = pin_project(&dir, &root).unwrap();
    let vcs = Repository::default();
    assert_eq!(judge_root(&vcs, &rec), TeardownVerdict::Gone);
    assert!(vcs.calls.borrow().is_empty());
    assert_eq!(sweep_worktrees(&dir, &vcs, &|_| Err("held".into())).failures.len(), 1);
    assert_eq!(registered_project_of(&dir, &root), Some(rec.clone()));
    assert_eq!(sweep_worktrees(&dir, &vcs, &|_| Ok(())).torn, [rec.root.clone()]);
    assert!(!tear_down_root(&dir, &vcs, &rec, &|_| Ok(())).unwrap());
}
