// codechi:test zit
use std::fs;

use super::cold_start::ColdStart;
use super::decide_cold_start::decide_cold_start;
use crate::registry::child_branch;
use ::repo_state::git::temp_dir;
use ::shared::git::default_vcs;
use ::store::location::database_path_in;
use ::store::Store;

#[test]
fn zit_job_start_goes_to_the_own_layer_a_finished_index_or_a_build() {
    let folder = Some(".custom");
    for (case, expected) in [
        ("child-with-finished-index", ColdStart::OwnLayer),
        ("finished", ColdStart::AlreadyBuilt),
        ("stray", ColdStart::Build),
        ("empty", ColdStart::Build),
    ] {
        let root = temp_dir(case);
        let db = database_path_in(&root, folder);
        if case == "child-with-finished-index" {
            child_branch(&root);
        }
        if matches!(case, "finished" | "child-with-finished-index") {
            Store::open_writer(&db).unwrap().finish_index_job(&Default::default(), &[("fixture", "value")], 1).unwrap();
        }
        if case == "stray" {
            fs::create_dir_all(db.parent().unwrap()).unwrap();
            fs::write(db, b"stray").unwrap();
        }
        assert_eq!(decide_cold_start(&default_vcs(), &root, folder), expected, "{case}");
    }
}
