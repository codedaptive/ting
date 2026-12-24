// codechi:test zut
use std::ffi::OsStr;

use super::rebuild_entry_of;

#[test]
fn rebuild_entry_of_cases() {
    for (name, expected) in [
        ("ccting.db", true),
        ("ccting.db-wal", true),
        ("ccting.db-shm", true),
        ("ccting.db-journal", true),
        ("ccting-own-3.db", true),
        ("ccting-search.db", true),
        ("ccting-search-delta.db", true),
        ("ccting-search-base-4.db", true),
        ("ccting-search-base-4.db-wal", true),
        ("ccting-own-3.search-delta.db", true),
        ("writer.pid", false),
        ("db.key", false),
        (".gitignore", false),
        ("rebuild", false),
        ("ccting.db.seed-1-ab.tmp", false),
        ("ccting-search-base-4.db.tmp", false),
        ("notes.txt", false),
        ("ccting.db.bak", false),
    ] {
        assert_eq!(rebuild_entry_of(OsStr::new(name)), expected, "{name}");
    }
}
