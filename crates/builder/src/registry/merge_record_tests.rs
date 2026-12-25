// codechi:test zit
use super::{merge_record, RegisterOptions, RegisteredProject};

fn existing() -> RegisteredProject {
    RegisteredProject {
        root: "/old/root".into(),
        common_dir: Some("/old/common".into()),
        flags: 3,
        registered_at: "2026-01-01T00:00:00Z".into(),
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
        }
    );
}

#[test]
fn new_record_takes_the_given_common_dir() {
    let options = RegisterOptions {
        common_dir: Some("/new/common".into()),
        ..RegisterOptions::default()
    };
    assert_eq!(
        merge_record(None, "/new/root", &options, "2026-11-12T00:00:00Z"),
        RegisteredProject {
            root: "/new/root".into(),
            common_dir: Some("/new/common".into()),
            flags: 0,
            registered_at: "2026-11-12T00:00:00Z".into(),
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
        }
    );
}

#[test]
fn new_common_dir_replaces_the_old_one() {
    let result = merge_record(
        Some(existing()),
        "/new/root",
        &RegisterOptions {
            common_dir: Some("/new/common".into()),
            ..RegisterOptions::default()
        },
        "2026-11-12T00:00:00Z",
    );
    assert_eq!(result.common_dir.as_deref(), Some("/new/common"));
    assert_eq!(result.registered_at, "2026-01-01T00:00:00Z");
}
