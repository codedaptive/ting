//! bin/judged-tree.sh: the judged commit is read from TESSERA_BIN's version, else TESSERA_BUILD_COMMIT, and its paths
//! are copied out of git; a missing, unknown or absent commit, or a path absent at it, is a usage error.
use std::fs;
use std::os::unix::fs::PermissionsExt;

use crate::cleanup::{base_env, build_sandbox, commit_tree, run_sh, set_var};
use crate::test_dir::TestDir;

const SOURCE: &str = "pub fn judged() -> u8 { 9 }\n";
const DOCS: &str = "# Resolve\nconfidence 0.9 means a resolved call\n";

fn judged_tree_sh_copies_the_judged_commits_paths_or_refuses() {
    let root = TestDir::new("judged-tree");
    let corpus = build_sandbox(&root.path, &[]);
    let full = commit_tree(&root.path, &[("crates/x.rs", SOURCE), ("docs/lanes/resolve.md", DOCS)]);
    let bin = root.path.join("fake-ccting");
    fs::write(&bin, "#!/bin/sh\necho \"0.1.0 ($FAKE_COMMIT)\"\n").unwrap();
    fs::set_permissions(&bin, fs::Permissions::from_mode(0o755)).unwrap();
    let short = &full[..12];
    // (row, the commit the version names, TESSERA_BUILD_COMMIT, the paths asked, the exit).
    let cases: [(&str, &str, Option<&str>, &[&str], i32); 5] = [
        ("version names the commit", short, None, &["crates", "docs/lanes/resolve.md"], 0),
        ("unknown, build commit set", "unknown", Some(full.as_str()), &["crates"], 0),
        ("unknown, no build commit", "unknown", None, &["crates"], 2),
        ("commit not in the repo", "0123456789ab", None, &["crates"], 2),
        ("path absent at the commit", short, None, &["docs/absent.md"], 2),
    ];
    for (n, (row, named, build, paths, code)) in cases.into_iter().enumerate() {
        let dest = root.path.join(format!("out-{n}"));
        let mut env = base_env(&root.path, &corpus);
        set_var(&mut env, "TESSERA_BIN", &bin.display().to_string());
        set_var(&mut env, "FAKE_COMMIT", named);
        match build {
            Some(commit) => set_var(&mut env, "TESSERA_BUILD_COMMIT", commit),
            None => env.retain(|(k, _)| k != "TESSERA_BUILD_COMMIT"),
        }
        let dest_arg = dest.display().to_string();
        let args: Vec<&str> = std::iter::once(dest_arg.as_str()).chain(paths.iter().copied()).collect();
        let script = root.path.join("crates/tessera-parity/tests/parity/bin/judged-tree.sh");
        let out = run_sh(&script, &args, &env);
        assert_eq!(out.code, code, "{row}: {}{}", out.stdout, out.stderr);
        if code != 0 {
            assert!(!dest.exists(), "{row}: {} was made", dest.display());
            continue;
        }
        assert_eq!(out.stdout, format!("{full}\n"), "{row}");
        assert_eq!(fs::read_to_string(dest.join("crates/x.rs")).unwrap(), SOURCE, "{row}");
    }
}

case_table! {
    judged_tree_sh_copies_the_judged_commits_paths_or_refuses,
}
