// codechi:test zit
use super::build_finished::build_finished;
use crate::registry::child_branch;
use ::repo_state::git::temp_dir;
use ::store::location::database_path;
use ::store::Store;

#[test]
fn build_finished_reads_a_plain_index_and_never_a_layered_folders_ccting_db() {
    for (name, layered, stray, finished, expected) in [
        ("plain-no-index", false, false, false, false),
        ("plain-not-a-store", false, true, false, false),
        ("plain-finished", false, false, true, true),
        ("layered-beside-a-finished-index", true, false, true, false),
    ] {
        let state = temp_dir("build-finished-state");
        let root = temp_dir(name);
        let db = database_path(&root);
        if layered {
            child_branch(&root);
        }
        if stray {
            std::fs::create_dir_all(db.parent().unwrap()).unwrap();
            std::fs::write(&db, "not sqlite").unwrap();
        }
        if finished {
            Store::open_writer(&db).unwrap().finish_index_job(&Default::default(), &[("fixture", "value")], 1).unwrap();
        }
        assert_eq!(build_finished(&state, &root, None), expected, "{name}");
    }
}
