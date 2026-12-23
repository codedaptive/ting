// codechi:test rit
use crate::process_slot::process_slot;
use crate::project_register_command::worktree;
use crate::repo::Repo;
use crate::cli_server::Server;
use ::builder::registry::{project_layer_of, registered_project_of};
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
fn zit_project_register_records_nothing_through_the_server() {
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
            let expected = (Some(0), "[OK] Registration is no longer needed, because a folder's chain comes from version control.\n".to_string(), String::new());
            let base = match case {
                "another repository's working copy" => foreign.repo(),
                "a subfolder" => repo.join("src"),
                "the folder itself" => wt.clone(),
                "a chain that loops back" => {
                    assert_eq!(register(&server, &fixture.dir, &repo, &wt), expected, "{case}: setup");
                    assert_eq!(project_layer_of(&state, &repo), None, "{case}: setup");
                    assert!(registered_project_of(&state, &repo).is_none(), "{case}: setup");
                    repo
                }
                _ => repo,
            };
            assert_eq!(register(&server, &fixture.dir, &wt, &base), expected, "{case}");
            assert_eq!(project_layer_of(&state, &wt), None, "{case}");
            assert!(registered_project_of(&state, &wt).is_none(), "{case}");
        }));
        if result.is_err() {
            failures.push(case);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
