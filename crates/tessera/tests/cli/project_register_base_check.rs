// codechi:test rit
//! `project register` through the built binary and the machine server refuses a bad base with the builder's base
//! check (server spec rules 11 and 40): another repository's working copy, a subfolder, the folder itself and a chain
//! of bases that leads back to the folder are each refused on stderr with exit 1 and nothing registered; a linked
//! worktree of the same repository is registered over it.

use crate::process_slot::process_slot;
use crate::project_register_command::worktree;
use crate::repo::Repo;
use crate::cli_server::Server;
use ::builder::registry::{project_layer_of, registered_project_of, ProjectKind, ProjectLayer};
use std::path::Path;

/// Runs `<program> project register <folder> --base <base>` with ASCII glyphs and no colour:
/// (exit code, stdout, stderr).
fn register(server: &Server, cwd: &Path, folder: &Path, base: &Path) -> (Option<i32>, String, String) {
    let output = server.command(cwd)
        .env("CCTING_ASCII", "1")
        .env("NO_COLOR", "1")
        .arg("project").arg("register").arg(folder).arg("--base").arg(base)
        .output().unwrap();
    (output.status.code(), String::from_utf8(output.stdout).unwrap(), String::from_utf8(output.stderr).unwrap())
}

#[test]
fn zit_project_register_refuses_a_bad_base_through_the_server() {
    let _slot = process_slot(false);
    let home = Repo::new("base-check-state");
    let state = home.dir.join("state");
    let server = Server::new(state.clone());
    let mut failures = Vec::new();
    for case in ["another repository's working copy", "a subfolder", "the folder itself", "a chain that loops back", "a good base"] {
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let (fixture, wt) = worktree(&format!("base-check-{}", case.replace([' ', '\''], "-")));
            let repo = fixture.repo();
            let foreign = Repo::new("base-check-foreign");
            let (w, r) = (wt.display().to_string(), repo.display().to_string());
            let (base, expected_err) = match case {
                "another repository's working copy" => (foreign.repo(), format!(
                    "[ERR] the base {}/repo is not a working copy of the repository of {w}\n", foreign.dir.display())),
                "a subfolder" => (repo.join("src"), format!(
                    "[ERR] the base {r}/src is not a working copy of the repository of {w}\n")),
                "the folder itself" => (wt.clone(), format!("[ERR] the base {w} is the folder itself\n")),
                "a chain that loops back" => {
                    let first = register(&server, &fixture.dir, &repo, &wt);
                    assert_eq!(first, (Some(0), format!("[OK] Registered {r} over {w}\n"), String::new()), "{case}: setup");
                    (repo.clone(), format!("[ERR] the bases of {r} lead back to {w}\n"))
                }
                _ => (repo.clone(), String::new()),
            };
            let actual = register(&server, &fixture.dir, &wt, &base);
            if case == "a good base" {
                assert_eq!(actual, (Some(0), format!("[OK] Registered {w} over {r}\n"), String::new()), "{case}");
                assert_eq!(project_layer_of(&state, &wt),
                    Some(ProjectLayer { root: w.clone(), kind: ProjectKind::Overlay, base: r.clone() }), "{case}");
            } else {
                assert_eq!(actual, (Some(1), String::new(), expected_err), "{case}");
                assert_eq!(project_layer_of(&state, &wt), None, "{case}");
                assert!(registered_project_of(&state, &wt).is_none(), "{case}");
            }
        }));
        if result.is_err() {
            failures.push(case);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
