// codechi:test zit
//! Tests of `unpinned_record`: the record it unpins and whether it must be written, without the disk.

use super::unpinned_record::unpinned_record;
use super::RegisteredProject;

fn record(flags: u32) -> RegisteredProject {
    RegisteredProject {
        root: "/root".into(),
        common_dir: Some("/repo.git".into()),
        flags,
        registered_at: "2001-02-03T04:05:06Z".into(),
        seed_nonce: Some("seed-a".into()),
    }
}

#[test]
fn zut_pinned_record_loses_only_the_pin_and_is_written() {
    let (rec, write) = unpinned_record(record(3));
    assert_eq!(
        rec,
        RegisteredProject {
            root: "/root".into(),
            common_dir: Some("/repo.git".into()),
            flags: 2,
            registered_at: "2001-02-03T04:05:06Z".into(),
            seed_nonce: Some("seed-a".into()),
        }
    );
    assert!(write);
}

#[test]
fn zut_unpinned_record_is_unchanged_and_not_written() {
    let (rec, write) = unpinned_record(record(2));
    assert_eq!(
        rec,
        RegisteredProject {
            root: "/root".into(),
            common_dir: Some("/repo.git".into()),
            flags: 2,
            registered_at: "2001-02-03T04:05:06Z".into(),
            seed_nonce: Some("seed-a".into()),
        }
    );
    assert!(!write);
}
