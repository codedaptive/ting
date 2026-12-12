// codechi:test zut
use super::is_seed_source;

#[test]
fn source_requires_database_initialized_and_no_rebuild_fence() {
    let cases = [
        (false, false, false, false, false),
        (false, false, false, true, false),
        (false, false, true, false, false),
        (false, false, true, true, false),
        (false, true, false, false, false),
        (false, true, false, true, false),
        (false, true, true, false, false),
        (false, true, true, true, false),
        (true, false, false, false, false),
        (true, false, false, true, false),
        (true, false, true, false, false),
        (true, false, true, true, false),
        (true, true, false, false, true),
        (true, true, false, true, false),
        (true, true, true, false, false),
        (true, true, true, true, false),
    ];
    for (db, initialized, held, pid_file, expected) in cases {
        for (overlay, complete, expected) in [
            (false, true, expected),
            (true, true, false),
            (false, false, false),
            (true, false, false),
        ] {
            assert_eq!(is_seed_source(db, initialized, held, pid_file, overlay, complete), expected,
                "db={db} initialized={initialized} held={held} pid_file={pid_file} overlay={overlay} complete={complete}");
        }
    }
}
