//! The usage errors of the scripts whose harness.conf variable has no default.
use std::fs;

use crate::cleanup::{base_env, build_sandbox, run_sh, set_var};
use crate::test_dir::TestDir;

fn each_unset_variable_is_a_usage_error_naming_it() {
    // (script, its arguments, the variable left unset). PARITY_WORK is an empty folder, so prepare-fork.sh finds no
    // built fork and prepare-corpus.sh no corpus cache, and each script reaches its check of the variable.
    let cases = [
        ("prepare-fork.sh", &[][..], "FORK_SOURCE"),
        ("prepare-corpus.sh", &[][..], "CORPUS_SOURCE"),
        ("lang-fetch.sh", &[][..], "LANG_TEST_DIR"),
        ("lang-harness.sh", &["fork"][..], "LANG_TEST_DIR"),
    ];
    for (script, args, var) in cases {
        let root = TestDir::new("harness-conf-usage");
        let commit = build_sandbox(&root.path, &[]);
        let work = root.path.join("empty-work");
        fs::create_dir_all(&work).unwrap();
        let mut env = base_env(&root.path, &commit);
        set_var(&mut env, "PARITY_WORK", &work.display().to_string());
        env.retain(|(k, _)| k != var);
        let out = run_sh(&root.path.join("crates/tessera-parity/tests/parity/bin").join(script), args, &env);
        assert_eq!(out.code, 2, "{script}: {}{}", out.stdout, out.stderr);
        assert!(out.stderr.contains(var), "{script}: stderr does not name {var}: {}", out.stderr);
    }
}

case_table! {
    each_unset_variable_is_a_usage_error_naming_it,
}
