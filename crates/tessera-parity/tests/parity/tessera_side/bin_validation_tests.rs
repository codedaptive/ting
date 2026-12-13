//! C4: with TESSERA_BIN unset, missing, not executable or not a regular file, every verb but db-name and
//! index-folder answers `tessera: not built` on stderr with exit 3, and db-name still answers `ccting.db`,
//! index-folder `.ccting`; a built TESSERA_BIN is never run for db-name, which answers `ccting.db` too. These hold on
//! today's placeholder too; they guard C4 through the rewrite (the rewrite must not start a missing binary).
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use super::{fake_calls, run_adapter, side_dir, side_env, side_path};

fn assert_not_built(root: &Path, env: &[(String, String)], case: &str) {
    let repo = side_path(root, "repo");
    let r = repo.as_str();
    let verbs: [&[&str]; 9] = [
        &["version"],
        &["index", r],
        &["sync", r],
        &["query", r, "node", "CodexMemoryStore"],
        &["cli", r, "node", "CodexMemoryStore"],
        &["call", r, "status", "{}"],
        &["jobs"],
        &["open-dbs"],
        &["stop"],
    ];
    for verb in verbs {
        let run = run_adapter(root, verb, env);
        assert_eq!(run.code, 3, "{case}: {verb:?} exit; {run:?}");
        assert!(
            run.stderr.contains("tessera: not built"),
            "{case}: {verb:?} stderr {:?}",
            run.stderr
        );
    }
    for (verb, expected) in [("db-name", "ccting.db\n"), ("index-folder", ".ccting\n")] {
        let run = run_adapter(root, &[verb], env);
        assert_eq!((run.code, run.stdout.as_str()), (0, expected), "{case}: {verb}; {run:?}");
    }
    assert!(fake_calls(root).is_empty(), "{case}: the fake was run");
}

fn env_with_bin(root: &Path, bin: Option<String>) -> Vec<(String, String)> {
    let mut env: Vec<_> = side_env(root)
        .into_iter()
        .filter(|(k, _)| k != "TESSERA_BIN")
        .collect();
    if let Some(bin) = bin {
        env.push(("TESSERA_BIN".to_string(), bin));
    }
    env
}

fn unset_bin_is_not_built() {
    let dir = side_dir("bin-unset");
    assert_not_built(&dir.path, &env_with_bin(&dir.path, None), "unset");
}

fn missing_bin_is_not_built() {
    let dir = side_dir("bin-missing");
    let bin = dir.path.join("fake/absent").display().to_string();
    assert_not_built(&dir.path, &env_with_bin(&dir.path, Some(bin)), "missing");
}

fn non_executable_bin_is_not_built() {
    let dir = side_dir("bin-noexec");
    let bin = dir.path.join("fake/tessera");
    fs::set_permissions(&bin, fs::Permissions::from_mode(0o644)).unwrap();
    let env = env_with_bin(&dir.path, Some(bin.display().to_string()));
    assert_not_built(&dir.path, &env, "not executable");
}

fn directory_bin_is_not_built() {
    let dir = side_dir("bin-dir");
    let env = env_with_bin(&dir.path, Some(side_path(&dir.path, "repo")));
    assert_not_built(&dir.path, &env, "a directory");
}

fn db_name_of_a_built_bin_is_ccting_db_without_running_it() {
    let dir = side_dir("bin-db-name");
    let run = run_adapter(&dir.path, &["db-name"], &side_env(&dir.path));
    assert_eq!((run.code, run.stdout.as_str()), (0, "ccting.db\n"), "{run:?}");
    assert!(fake_calls(&dir.path).is_empty(), "the fake was run");
}

case_table! {
    unset_bin_is_not_built,
    missing_bin_is_not_built,
    non_executable_bin_is_not_built,
    directory_bin_is_not_built,
    db_name_of_a_built_bin_is_ccting_db_without_running_it,
}
