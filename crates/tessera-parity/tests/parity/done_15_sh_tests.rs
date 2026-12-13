//! bin/done-15.sh's mapping of a failed bin/prepare-corpus.sh, on macOS: CORPUS_SOURCE unset stays a usage error
//! (exit 2), any other failure is a failed step (exit 1), never "not a release build" (3) or a verdict code, and
//! neither the Rust step nor the evidence folder is reached.
//! Tessera is a copy of the stripped /usr/bin/true, which require_release_bin accepts; the drive's release check
//! runs only on macOS, so the whole file is macOS only.
#![cfg(target_os = "macos")]
use std::fs;
use std::os::unix::fs::PermissionsExt;

use crate::cleanup::{base_env, build_sandbox, run_sh, set_var};
use crate::test_dir::TestDir;

/// A row: its name, CORPUS_SOURCE removed from the environment, a `git` that exits 3 first on PATH, and the exit.
type Row = (&'static str, bool, bool, i32);

fn done_15_sh_maps_prepare_corpus_exits() {
    let rows: [Row; 2] = [
        ("CORPUS_SOURCE unset", true, false, 2),
        ("git exits 3", false, true, 1),
    ];
    for (row, unset_source, git_fails, code) in rows {
        let root = TestDir::new("done-15-sh");
        let corpus = build_sandbox(&root.path, &[]);
        let work = root.path.join("work");
        // The sandbox holds the corpus cache; without it prepare-corpus must make it.
        fs::remove_dir_all(work.join("corpus")).unwrap();
        let bin = root.path.join("tessera-true");
        fs::copy("/usr/bin/true", &bin).unwrap();
        let mut env = base_env(&root.path, &corpus);
        set_var(&mut env, "TESSERA_BIN", &bin.display().to_string());
        if unset_source {
            env.retain(|(k, _)| k.as_str() != "CORPUS_SOURCE");
        }
        if git_fails {
            let shim = root.path.join("git-shim");
            fs::create_dir_all(&shim).unwrap();
            fs::write(shim.join("git"), "#!/bin/sh\nexit 3\n").unwrap();
            fs::set_permissions(shim.join("git"), fs::Permissions::from_mode(0o755)).unwrap();
            let path = env.iter().find(|(k, _)| k.as_str() == "PATH").map(|(_, v)| v.clone()).unwrap();
            set_var(&mut env, "PATH", &format!("{}:{path}", shim.display()));
        }
        let out = run_sh(&root.path.join("crates/tessera-parity/tests/parity/bin/done-15.sh"), &[], &env);
        assert_eq!(out.code, code, "{row}: {}{}", out.stdout, out.stderr);
        assert!(!root.path.join("ccjin.log").exists(), "{row}: the Rust step ran");
        assert!(!work.join("done-15").exists(), "{row}: the evidence folder was made");
    }
}

case_table! {
    done_15_sh_maps_prepare_corpus_exits,
}
