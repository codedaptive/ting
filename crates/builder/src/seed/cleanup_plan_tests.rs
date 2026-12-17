// codechi:test zut
use super::cleanup_plan;

#[test]
fn cleanup_requires_ownership_no_database_and_lock_for_gitignore() {
    let cases = [
        (false, false, false, false, false, false),
        (false, false, false, true,  false, false),
        (false, false, true,  false, true,  false),
        (false, false, true,  true,  true,  false),
        (false, true,  false, false, false, false),
        (false, true,  false, true,  false, true),
        (false, true,  true,  false, true,  false),
        (false, true,  true,  true,  true,  true),
        (true,  false, false, false, false, false),
        (true,  false, false, true,  false, false),
        (true,  false, true,  false, false, false),
        (true,  false, true,  true,  false, false),
        (true,  true,  false, false, false, false),
        (true,  true,  false, true,  false, false),
        (true,  true,  true,  false, false, false),
        (true,  true,  true,  true,  false, false),
    ];
    for (db, lock, wal, gitignore, remove_wal, remove_gitignore) in cases {
        let plan = cleanup_plan(db, lock, wal, gitignore);
        assert_eq!(plan.remove_wal, remove_wal, "db={db} lock={lock} wal={wal} gitignore={gitignore}");
        assert_eq!(plan.remove_gitignore, remove_gitignore, "db={db} lock={lock} wal={wal} gitignore={gitignore}");
    }
}
