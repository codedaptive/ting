// codechi:test zit
//! The usage errors of the scripts whose harness.conf variable has no default.
use std::fs;
use std::path::Path;

use crate::cleanup::{base_env, build_sandbox, run_sh, set_var};
use crate::test_dir::TestDir;

const RUN_SHAPE: &str = "scenarios/lineage/run-shape.sh";

#[test]
fn each_unset_variable_is_a_usage_error_naming_it() {
    let cases = [
        ("prepare-fork.sh", &[][..], "FORK_SOURCE"),
        ("prepare-corpus.sh", &[][..], "CORPUS_SOURCE"),
        ("prepare-corpus.sh", &["ting"][..], "TING_CORPUS_SOURCE"),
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
        let out = run_sh(&root.path.join("crates/tessera/tests/parity/bin").join(script), args, &env);
        assert_eq!(out.code, 2, "{script}: {}{}", out.stdout, out.stderr);
        assert!(out.stderr.contains(var), "{script}: stderr does not name {var}: {}", out.stderr);
    }
}

#[test]
fn each_empty_large_setting_is_a_usage_error_naming_it() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity");
    let cases = [
        ("bin/prepare-corpus.sh", &["large"][..], &[("LARGE_CORPUS_COMMIT", "")][..], &[][..], "LARGE_CORPUS_COMMIT"),
        ("bin/prepare-corpus.sh", &["large"][..], &[][..], &["LARGE_CORPUS_SOURCE"][..], "LARGE_CORPUS_SOURCE"),
        (RUN_SHAPE, &["large", "plain-4"][..], &[("LARGE_NARROW", "")][..], &[][..], "LARGE_NARROW"),
        (RUN_SHAPE, &["large", "plain-4"][..], &[("LARGE_WIDE", "")][..], &[][..], "LARGE_WIDE"),
    ];
    let mut failed = Vec::new();
    for (script, args, set, removed, var) in cases {
        let root = TestDir::new("harness-conf-large");
        let commit = build_sandbox(&root.path, &[]);
        let parity = root.path.join("crates/tessera/tests/parity");
        fs::create_dir_all(parity.join("scenarios/lineage")).unwrap();
        for file in ["run-shape.sh", "cases.sh", "rss.sh", "level_compare.sh", "storage.sh", "given.sh", "shapes.tsv"] {
            let file = Path::new("scenarios/lineage").join(file);
            fs::copy(source.join(&file), parity.join(&file)).unwrap();
        }
        let work = root.path.join("empty-work");
        fs::create_dir_all(&work).unwrap();
        let mut env = base_env(&root.path, &commit);
        set_var(&mut env, "PARITY_WORK", &work.display().to_string());
        for (key, value) in set {
            set_var(&mut env, key, value);
        }
        env.retain(|(k, _)| !removed.contains(&k.as_str()));
        let answers = root.path.join("answers");
        let dirs = [root.path.join("run").display().to_string(), answers.display().to_string()];
        let mut argv = args.to_vec();
        if script == RUN_SHAPE {
            argv.extend(dirs.iter().map(String::as_str));
        }
        let out = run_sh(&parity.join(script), &argv, &env);
        let mut wrong = Vec::new();
        if out.code != 2 {
            wrong.push(format!("exit {}, want 2", out.code));
        }
        if !out.stderr.contains(var) {
            wrong.push(format!("stderr does not name {var}"));
        }
        if script == RUN_SHAPE && answers.exists() {
            wrong.push("answers folder created".to_string());
        }
        if !wrong.is_empty() {
            failed.push(format!("{script} {var}: {}; stdout: {} stderr: {}", wrong.join(", "), out.stdout, out.stderr));
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}
