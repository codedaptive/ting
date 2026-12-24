// codechi:test rit

use ::store::location::seed_staging_name;
use repo_state::git::temp_dir;
use super::remove_dead_staging::remove_dead_staging;

#[test]
fn s124_dead_staging_is_removed_but_own_and_foreign_files_survive() {
    let root = temp_dir("dead-staging");
    let dead = root.join(seed_staging_name(4_000_000_000, "ab12"));
    let own = root.join(seed_staging_name(std::process::id(), "ab12"));
    let foreign = root.join("notes.txt");
    for path in [&dead, &own, &foreign] {
        std::fs::write(path, b"keep?").unwrap();
    }
    remove_dead_staging(&root);
    assert!(!dead.exists());
    assert_eq!(std::fs::read(own).unwrap(), b"keep?");
    assert_eq!(std::fs::read(foreign).unwrap(), b"keep?");
}
