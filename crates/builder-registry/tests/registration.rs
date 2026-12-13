use builder_registry::*;
use index_data::ProjectKind;
use repo_state::{fake_vcs::FakeVcs, git::temp_dir, VcsError};
use std::{fs, io::ErrorKind, time::Duration};

#[test]
fn metadata_updates() {
    let mut opts = RegisterOptions {
        common_dir: Some("/old".into()),
        seeded: true,
        seed_nonce: Some("old".into()),
        ..Default::default()
    };
    let old = merge_record(None, "/old", &opts, "first");
    opts.common_dir = Some("/new".into());
    opts.seed_nonce = Some("new".into());
    opts.seeded = false;
    let new = merge_record(Some(old), "/root", &opts, "second");
    assert_eq!(new.root, "/root");
    assert_eq!(new.registered_at, "first");
    assert_eq!(new.flags, PROJECT_FLAG_SEEDED);
    assert_eq!(new.seed_nonce.as_deref(), Some("new"));
    assert_eq!(new.common_dir.as_deref(), Some("/new"));
}

#[test]
fn rejects_unrelated_and_unreadable_bases() {
    let root = temp_dir("checked-root");
    let base_dir = temp_dir("checked-base");
    let base = base_dir.canonicalize().unwrap();
    let state = temp_dir("checked-state");
    let opts = RegisterOptions {
        kind: Some(ProjectKind::Index),
        base: Some(base.to_string_lossy().into_owned()),
        ..Default::default()
    };
    let mut vcs = FakeVcs::default();
    let rejected = |vcs: &FakeVcs, kind| {
        assert_eq!(
            register_project_over(&state, &root, &opts, vcs).unwrap_err().kind(),
            kind
        );
        assert!(registered_project_of(&state, &root).is_none());
        assert!(copy_in_applies(&state, &root));
    };
    rejected(&vcs, ErrorKind::Other);
    vcs.working_copy_root = Box::new(|_| Err(VcsError::NotAWorkingCopy));
    rejected(&vcs, ErrorKind::InvalidInput);
    vcs.working_copy_root = Box::new(|path| Ok(path.parent().unwrap().into()));
    rejected(&vcs, ErrorKind::InvalidInput);
    vcs.working_copy_root = Box::new(|path| Ok(path.into()));
    vcs.shared_store = Box::new(|path| Ok(path.into()));
    rejected(&vcs, ErrorKind::InvalidInput);
    vcs.shared_store = Box::new(|_| Ok("/common".into()));
    let file = layer_path(&state, &base.to_string_lossy());
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, r#"{"root":"another","kind":"index","base":"elsewhere"}"#).unwrap();
    assert!(project_layer_of(&state, &base).is_none());
    rejected(&vcs, ErrorKind::InvalidInput);
}

#[test]
fn seeded_index_is_discarded_once() {
    let dir = temp_dir("seeded");
    let seed = RegisterOptions {
        seeded: true,
        ..Default::default()
    };
    register_project(&dir, &dir, &seed).unwrap();
    let opts = RegisterOptions {
        kind: Some(ProjectKind::Index),
        base: Some("/base".into()),
        ..Default::default()
    };
    let called = std::cell::Cell::new(false);
    register_project_with(&dir, &dir, &opts, &|path| {
        assert_eq!(path, &*dir);
        assert!(!copy_in_applies(&dir, path));
        assert!(!called.replace(true));
        Ok(())
    })
    .unwrap();
    assert!(called.get());
    register_project_over_with(&dir, &dir, &opts, &FakeVcs::default(), &|_| panic!()).unwrap();
    let change = RegisterOptions {
        kind: Some(ProjectKind::Overlay),
        ..opts
    };
    assert!(register_project(&dir, &dir, &change).is_err());
    assert!(unregister_project(&dir, &dir).unwrap());
    assert!(copy_in_applies(&dir, &dir));
}

#[test]
fn registry_io_errors() {
    let state = temp_dir("io");
    let root = state.join("root");
    fs::write(registry_dir(&state), "file").unwrap();
    assert!(with_record_lock(&state, "/root", Duration::ZERO, || Ok(())).is_err());
    assert!(register_project(&state, &root, &RegisterOptions::default()).is_err());
    assert!(pin_project(&state, &root).is_err());
    assert!(unpin_project(&state, &root).is_err());
    assert!(unregister_project(&state, &root).is_err());
}
