// codechi:test zit
use super::{merge_record, RegisterOptions, RegisteredProject};

fn existing() -> RegisteredProject {
    RegisteredProject {
        root: "/old/root".into(),
        common_dir: Some("/old/common".into()),
        flags: 3,
        registered_at: "2026-01-01T00:00:00Z".into(),
        seed_nonce: Some("old-nonce".into()),
    }
}

#[test]
fn new_default_record_uses_canonical_root_and_supplied_time() {
    assert_eq!(
        merge_record(None, "/new/root", &RegisterOptions::default(), "2026-11-12T00:00:00Z"),
        RegisteredProject {
            root: "/new/root".into(),
            common_dir: None,
            flags: 0,
            registered_at: "2026-11-12T00:00:00Z".into(),
            seed_nonce: None,
        }
    );
}

#[test]
fn new_record_applies_seed_options() {
    let options = RegisterOptions {
        seeded: true,
        common_dir: Some("/new/common".into()),
        seed_nonce: Some("new-nonce".into()),
        ..RegisterOptions::default()
    };
    assert_eq!(
        merge_record(None, "/new/root", &options, "2026-11-12T00:00:00Z"),
        RegisteredProject {
            root: "/new/root".into(),
            common_dir: Some("/new/common".into()),
            flags: 2,
            registered_at: "2026-11-12T00:00:00Z".into(),
            seed_nonce: Some("new-nonce".into()),
        }
    );
}

#[test]
fn existing_record_keeps_flags_metadata_and_time_but_updates_root() {
    assert_eq!(
        merge_record(Some(existing()), "/new/root", &RegisterOptions::default(), "2026-11-12T00:00:00Z"),
        RegisteredProject {
            root: "/new/root".into(),
            common_dir: Some("/old/common".into()),
            flags: 3,
            registered_at: "2026-01-01T00:00:00Z".into(),
            seed_nonce: Some("old-nonce".into()),
        }
    );
}

#[test]
fn seeding_ors_flag_without_clearing_pinned() {
    let mut pinned = existing();
    pinned.flags = 1;
    let result = merge_record(
        Some(pinned),
        "/new/root",
        &RegisterOptions { seeded: true, ..RegisterOptions::default() },
        "2026-11-12T00:00:00Z",
    );
    assert_eq!(result.flags, 3);
}

#[test]
fn new_common_dir_and_nonempty_nonce_replace_old_values() {
    let result = merge_record(
        Some(existing()),
        "/new/root",
        &RegisterOptions {
            seeded: false,
            common_dir: Some("/new/common".into()),
            seed_nonce: Some("new-nonce".into()),
            ..RegisterOptions::default()
        },
        "2026-11-12T00:00:00Z",
    );
    assert_eq!(result.common_dir.as_deref(), Some("/new/common"));
    assert_eq!(result.seed_nonce.as_deref(), Some("new-nonce"));
    assert_eq!(result.registered_at, "2026-01-01T00:00:00Z");
}

#[test]
fn empty_nonce_does_not_replace_existing_nonce() {
    let result = merge_record(
        Some(existing()),
        "/new/root",
        &RegisterOptions { seed_nonce: Some(String::new()), ..RegisterOptions::default() },
        "2026-11-12T00:00:00Z",
    );
    assert_eq!(result.seed_nonce.as_deref(), Some("old-nonce"));
}

#[test]
fn empty_nonce_on_new_record_is_not_stored() {
    let result = merge_record(
        None,
        "/new/root",
        &RegisterOptions { seed_nonce: Some(String::new()), ..RegisterOptions::default() },
        "2026-11-12T00:00:00Z",
    );
    assert_eq!(result.seed_nonce, None);
}
