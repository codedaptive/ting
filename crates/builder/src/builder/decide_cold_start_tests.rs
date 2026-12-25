// codechi:test zit
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::cold_start::ColdStart;
use super::decide_cold_start::decide_cold_start;
use ::repo_state::git::temp_dir;
use ::shared::git::default_vcs;
use ::store::location::database_path_in;
use ::store::Store;

fn child_branch(root: &Path) {
    for args in [
        &["init", "-q", "-b", "main"][..],
        &["config", "ccvcslib.trunk", "main"],
        &["commit", "-q", "--allow-empty", "-m", "base"],
        &["checkout", "-q", "-b", "child"],
        &["config", "branch.child.ccvcslibparent", "main"],
    ] {
        let status = Command::new("git")
            .current_dir(root)
            .env("HOME", root)
            .env("XDG_CONFIG_HOME", root)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .args(["-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid"])
            .args(args)
            .status()
            .unwrap();
        assert!(status.success(), "{args:?}");
    }
}

#[test]
fn zit_job_start_prefers_a_finished_target_and_never_seeds_over_a_file() {
    let state = temp_dir("decide-cold-start");
    let folder = Some(".custom");
    for (case, expected) in [
        ("child-with-finished-copy", ColdStart::OwnLayer),
        ("finished", ColdStart::AlreadyBuilt),
        ("stray", ColdStart::Build),
        ("sibling", ColdStart::Seed(PathBuf::from("/source"))),
        ("empty", ColdStart::Build),
    ] {
        let root = temp_dir(case);
        let db = database_path_in(&root, folder);
        if case == "child-with-finished-copy" {
            child_branch(&root);
        }
        if matches!(case, "finished" | "child-with-finished-copy") {
            Store::open_writer(&db).unwrap().finish_index_job(&Default::default(), &[("fixture", "value")], 1).unwrap();
        }
        if case == "stray" {
            fs::create_dir_all(db.parent().unwrap()).unwrap();
            fs::write(db, b"stray").unwrap();
        }
        let start = decide_cold_start(&state, &default_vcs(), &root, folder, &|path, found_folder| {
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
