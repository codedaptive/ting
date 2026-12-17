// codechi:test zit
use std::fs;
use std::path::PathBuf;

use super::cold_start::ColdStart;
use super::decide_cold_start::decide_cold_start;
use ::repo_state::git::temp_dir;
use ::store::location::database_path_in;
use ::store::Store;

#[test]
fn zit_job_start_prefers_a_finished_target_and_never_seeds_over_a_file() {
    let state = temp_dir("decide-cold-start");
    let folder = Some(".custom");
    for (case, expected) in [
        ("finished", ColdStart::AlreadyBuilt),
        ("stray", ColdStart::Build),
        ("sibling", ColdStart::Seed(PathBuf::from("/source"))),
        ("empty", ColdStart::Build),
    ] {
        let root = temp_dir(case);
        let db = database_path_in(&root, folder);
        if case == "finished" {
            Store::open_writer(&db).unwrap().finish_index_job(&Default::default(), &[("fixture", "value")], 1).unwrap();
        }
        if case == "stray" {
            fs::create_dir_all(db.parent().unwrap()).unwrap();
            fs::write(db, b"stray").unwrap();
        }
        let start = decide_cold_start(&state, &root, folder, &|path, found_folder| {
            assert_eq!(found_folder, folder);
            match case {
                "sibling" => Some((path.to_path_buf(), PathBuf::from("/source"))),
                "empty" => None,
                _ => panic!("searched for a sibling with a {case} target"),
            }
        });
        assert_eq!(start, expected, "{case}");
    }
}
