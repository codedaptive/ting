// codechi:test zit
//! Tests of `pinned_record`: the record it pins and whether it must be written, without the disk.

use super::pinned_record::pinned_record;
use super::RegisteredProject;

fn seeded() -> RegisteredProject {
    RegisteredProject {
        root: "/root".into(),
        common_dir: Some("/repo.git".into()),
        flags: 2,
        registered_at: "2001-02-03T04:05:06Z".into(),
        seed_nonce: Some("seed-a".into()),
    }
}

#[test]
fn zut_no_record_gives_a_new_pinned_record_to_write() {
    let (rec, write) = pinned_record(None, "/root", "2026-11-14T00:00:00.000Z");
    assert_eq!(
        rec,
        RegisteredProject {
            root: "/root".into(),
            common_dir: None,
            flags: 1,
            registered_at: "2026-11-14T00:00:00.000Z".into(),
            seed_nonce: None,
        }
    );
    assert!(write);
}

#[test]
fn zut_seeded_record_gains_the_pin_and_keeps_its_fields() {
    let (rec, write) = pinned_record(Some(seeded()), "/root", "2026-11-14T00:00:00.000Z");
    assert_eq!(
        rec,
        RegisteredProject {
            root: "/root".into(),
            common_dir: Some("/repo.git".into()),
            flags: 3,
            registered_at: "2001-02-03T04:05:06Z".into(),
            seed_nonce: Some("seed-a".into()),
        }
    );
    assert!(write);
}

#[test]
fn zut_pinned_record_is_unchanged_and_not_written() {
    let pinned = RegisteredProject { flags: 3, ..seeded() };
    let (rec, write) = pinned_record(Some(pinned.clone()), "/root", "2026-11-14T00:00:00.000Z");
    assert_eq!(rec, pinned);
    assert!(!write);
}
