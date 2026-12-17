use builder_registry::*;
use index_data::ProjectKind;
use shared::test_support::TempDir;
use std::{fs, io, time::Duration};

#[test]
fn repinning_and_reregistration_preserve_the_seed_and_original_registration() {
    let dir = TempDir::new("pin");
    let options = RegisterOptions {
        seeded: true,
        seed_nonce: Some("original".into()),
        common_dir: Some("/git".into()),
        ..Default::default()
    };
    let seeded = register_project(&dir, &dir, &options).unwrap();
    let pinned = pin_project(&dir, &dir).unwrap();
    assert_eq!(pinned.flags, PROJECT_FLAG_PINNED | PROJECT_FLAG_SEEDED);
    let update = RegisterOptions { seed_nonce: Some(String::new()), ..Default::default() };
    assert_eq!(register_project(&dir, &dir, &update).unwrap(), pinned);
    assert_eq!(unpin_project(&dir, &dir).unwrap(), Some(seeded.clone()));
    assert_eq!(registered_project_of(&dir, &dir), Some(seeded));
}

#[test]
fn settlement_refuses_a_changed_record_and_removes_an_unchanged_layer_with_its_record() {
    let dir = TempDir::new("settle");
    let options = RegisterOptions { kind: Some(ProjectKind::Index), base: Some("/base".into()), ..Default::default() };
    let old = register_project(&dir, &dir, &options).unwrap();
    let pinned = pin_project(&dir, &dir).unwrap();
    assert_eq!(settle_project_if_unchanged(&dir, &old, || panic!("record changed")).unwrap(), SettleOutcome::Changed);
    assert_eq!(registered_project_of(&dir, &dir), Some(pinned.clone()));
    assert_eq!(
        settle_project_if_unchanged(&dir, &pinned, || Ok(RecordSettlement::UpdateCommonDir("/new".into()))).unwrap(),
        SettleOutcome::Updated
    );
    let updated = registered_project_of(&dir, &dir).unwrap();
    assert_eq!(updated.common_dir.as_deref(), Some("/new"));
    assert!(project_layer_of(&dir, &dir).is_some());
    assert_eq!(
        settle_project_if_unchanged(&dir, &updated, || Ok(RecordSettlement::Remove)).unwrap(),
        SettleOutcome::Removed
    );
    assert!(project_layer_of(&dir, &dir).is_none());
    assert_eq!(settle_project_if_unchanged(&dir, &updated, || panic!("record gone")).unwrap(), SettleOutcome::Gone);
}

#[test]
fn replacing_an_index_rolls_back_a_failed_drop_and_fixes_the_base_after_success() {
    let state = TempDir::new("layer");
    let root = TempDir::new("layer-root");
    let opts = RegisterOptions { kind: Some(ProjectKind::Overlay), base: Some("/base".into()), ..Default::default() };
    let error = register_project_with(&state, &root, &opts, &|_| Err(io::Error::other("busy"))).unwrap_err();
    assert_eq!(error.to_string(), "busy");
    assert!(copy_in_applies(&state, &root));
    assert!(registered_project_of(&state, &root).is_none());
    register_project_with(&state, &root, &opts, &|_| Ok(())).unwrap();
    assert!(!copy_in_applies(&state, &root));
    register_project_with(&state, &root, &opts, &|_| panic!("dropped twice")).unwrap();
    let changed = RegisterOptions { base: Some("/other".into()), ..opts };
    assert!(register_project(&state, &root, &changed).is_err());
    assert_eq!(project_layer_of(&state, &root).unwrap().base, "/base");
}

#[test]
fn recovery_replaces_a_stale_lock_but_leaves_a_new_owners_lock_alone() {
    let state = TempDir::new("recover-lock");
    let root = "/root";
    fs::create_dir_all(registry_dir(&state)).unwrap();
    let lock = record_path(&state, root).with_extension("json.lock");
    fs::write(&lock, format!("{}\n", std::process::id())).unwrap();
    with_record_lock(&state, root, Duration::from_secs(10), || {
        assert!(fs::read_to_string(&lock)?.starts_with(&format!("{}\n", std::process::id())));
        fs::write(&lock, "other owner")
    })
    .unwrap();
    assert_eq!(fs::read_to_string(&lock).unwrap(), "other owner");
    assert!(
        with_record_lock(&state, root, Duration::ZERO, || -> io::Result<()> { panic!("fresh lock taken") }).is_err()
    );
}

#[test]
fn rit_a_lock_a_live_other_process_holds_is_an_error_and_is_left_byte_for_byte() {
    use builder_folder::live_holder::LiveHolder;
    use std::cell::Cell;

    let dir = TempDir::new("record-lock-live-other");
    let root = "/x/worktree";
    let holder = LiveHolder::start();
    let mut name = record_path(&dir, root).into_os_string();
    name.push(".lock");
    let lock = std::path::PathBuf::from(name);
    fs::create_dir_all(lock.parent().unwrap()).unwrap();
    let body = format!("{}\n2026-11-13T00:00:00.000Z", holder.pid());
    fs::write(&lock, &body).unwrap();
    let ran = Cell::new(false);
    let error = with_record_lock(&dir, root, Duration::from_millis(50), || {
        ran.set(true);
        Ok(())
    })
    .unwrap_err();
    assert_eq!(
        error.to_string(),
        format!("The project registry record of {root} is locked by another process ({})", lock.display())
    );
    assert!(!ran.get(), "nothing runs under another process's lock");
    assert_eq!(fs::read_to_string(&lock).unwrap(), body);
}
