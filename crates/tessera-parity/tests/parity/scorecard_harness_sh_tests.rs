//! bin/scorecard-harness.sh asks each tool only the (answer, id) pairs every label file names,
//! scores them once through `ccjin run --live tessera-parity-score` and writes the SCORECARD text;
//! a relative `--out` names a file under the folder the script was run from. It rejects example
//! arguments, fails when the score step printed no summary line and refuses a `.sparse` path the
//! example lacks. The sandbox holds two hand-written examples: alpha, a one-commit git copy, and
//! beta, a sparse checkout of its `.sparse` list (Core unless a test sets another);
//! TESSERA_BIN is a copy of the stripped `/usr/bin/true`, a release build to require_release_bin.
use std::fs;

use crate::cleanup::{base_env, build_sandbox, fake_log, run_sh_in, set_var, ShRun, FORK_COMMIT};
use crate::test_dir::TestDir;

// Header, a comment line, a row with `-` fields, the same (callers, run) pair three times (once as
// reasons:callers), and a reasons:reach row whose id no other row names.
const ALPHA: &str = "# example alpha; language python; kind ambiguous\n\
    # a comment line\tnot\ta\trow\there\n\
    run\tdef\trun\tmain.py\t1\n\
    run\tcallers\tmain\tmain.py\t5\n\
    run\tcallers\tother\tmain.py\t9\n\
    run\treasons:callers\tnot-indexed\t-\t-\n\
    main\tcallees\trun\tmain.py\t5\n\
    main\tdef\t-\t-\t-\n\
    helper\treasons:reach\tnot-indexed\t-\t-\n";
const BETA: &str = "# example beta; language swift; kind incomplete\n\
    load\tdef\t-\t-\t-\n\
    load\tcallers\tinit\tCore/a.swift\t3\n";

// Per side, in example then sorted-pair order: (example, the cli arguments after the repo).
const ASKED: [(&str, &str); 7] = [
    ("alpha", "callees main -l 500 -j"),
    ("alpha", "callers run -l 500 -j"),
    ("alpha", "query main -l 50 -j"),
    ("alpha", "query run -l 50 -j"),
    ("alpha", "impact helper -d 50 -j"),
    ("beta", "callers load -l 500 -j"),
    ("beta", "query load -l 50 -j"),
];

const SCORECARD: &str = "STAND-IN SCORECARD\n\
    run: Run: Tessera `fake 0`, fork `fake 0`, \
    labels crates/tessera-parity/tests/parity/scorecard/labels/.\n\
    commit: fake 0\n";

/// Runs the script from the sandbox's `caller` folder, in a sandbox holding the two examples, with
/// `extra` environment variables and arguments, and `beta_sparse` as beta's `.sparse` list. `--out`
/// is `out` when given, else the sandbox's SCORECARD.md as an absolute path.
fn run_scorecard(extra: &[(&str, &str)], args: &[&str], out: Option<&str>, beta_sparse: &str) -> (TestDir, ShRun) {
    let root = TestDir::new("scorecard-harness");
    let commit = build_sandbox(&root.path, &[]);
    let parity = root.path.join("crates/tessera-parity/tests/parity/scorecard");
    let write = |rel: &str, text: &str| {
        let path = parity.join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    };
    write("labels/alpha.tsv", ALPHA);
    write("labels/beta.tsv", BETA);
    write("examples/alpha/main.py", "def run():\n    pass\n");
    write("examples/beta/Core/a.swift", "func load() {}\n");
    write("examples/beta/Extra/b.swift", "func extra() {}\n");
    write("examples/beta.sparse", beta_sparse);
    fs::create_dir_all(root.path.join("work/fork")).unwrap();
    fs::write(root.path.join("work/fork/.parity-built"), FORK_COMMIT).unwrap();
    let bin = root.path.join("true-copy");
    fs::copy("/usr/bin/true", &bin).unwrap();
    let mut env = base_env(&root.path, &commit);
    set_var(&mut env, "TESSERA_BIN", &bin.display().to_string());
    for (key, value) in extra {
        set_var(&mut env, key, value);
    }
    let out_file = root.path.join("SCORECARD.md").display().to_string();
    let mut arguments = vec!["--out", out.unwrap_or(&out_file)];
    arguments.extend_from_slice(args);
    let caller = root.path.join("caller");
    fs::create_dir_all(&caller).unwrap();
    let script = root
        .path
        .join("crates/tessera-parity/tests/parity/bin/scorecard-harness.sh");
    let run = run_sh_in(&script, &arguments, &env, &caller);
    (root, run)
}

fn scorecard_harness_asks_only_the_labelled_pairs_and_writes_the_scorecard() {
    let (root, out) = run_scorecard(&[], &[], None, "Core\n");
    assert_eq!(out.code, 0, "{}{}", out.stdout, out.stderr);
    let work = &root.path.join("work").display().to_string();
    let expected: Vec<String> = ["tessera", "fork"]
        .iter()
        .flat_map(|side| {
            ASKED.iter().map(move |(ex, args)| {
                format!("cli {work}/runs/scorecard-{side}/repos/{ex} {args}")
            })
        })
        .collect();
    let log = fake_log(&root.path);
    let asked: Vec<&str> = log.lines().filter(|line| line.starts_with("cli ")).collect();
    assert_eq!(asked, expected);
    let ccjin = fs::read_to_string(root.path.join("ccjin.log")).unwrap_or_default();
    assert_eq!(ccjin, "run --live tessera-parity-score\n");
    assert_eq!(fs::read_to_string(root.path.join("SCORECARD.md")).unwrap(), SCORECARD);
}

fn scorecard_harness_copies_a_sparse_example_as_a_sparse_checkout() {
    let (root, out) = run_scorecard(&[("FAKE_INDEX_SNAPSHOT", "1")], &[], None, "Core\n");
    assert_eq!(out.code, 0, "{}{}", out.stdout, out.stderr);
    let log = fs::read_to_string(root.path.join("index-snapshot.log")).unwrap();
    for side in ["tessera", "fork"] {
        let repos = root.path.join(format!("work/runs/scorecard-{side}/repos"));
        for (example, files, sparse) in [
            ("alpha", "./main.py\n", Some("fatal: this worktree is not sparse\n")),
            ("beta", "./Core/a.swift\n", Some("/Core\n")),
        ] {
            let header = format!("index {}\n", repos.join(example).display());
            let block = log.split(&header).nth(1).unwrap().split("index ").next().unwrap();
            let (before_sparse, sparse_output) = block.split_once("sparse:\n").unwrap();
            assert_eq!(before_sparse, format!("files:\n{files}status:\n"), "{side} {example}");
            if let Some(expected) = sparse {
                assert_eq!(sparse_output, expected, "{side} {example}");
            }
        }
    }
}

fn scorecard_harness_refuses_a_sparse_path_the_example_lacks() {
    let (_root, out) = run_scorecard(&[], &[], None, "Core\nNope\n");
    assert_eq!(out.code, 1, "{}{}", out.stdout, out.stderr);
    assert!(out.stderr.contains("scorecard-harness: beta.sparse lists 'Nope', which the example does not hold"), "{}", out.stderr);
    assert!(out.stderr.contains("cannot copy beta"), "{}", out.stderr);
}

fn scorecard_harness_writes_a_relative_out_under_the_folder_it_was_run_from() {
    let (root, out) = run_scorecard(&[], &[], Some("out/SCORECARD.md"), "Core\n");
    assert_eq!(out.code, 0, "{}{}", out.stdout, out.stderr);
    let written = fs::read_to_string(root.path.join("caller/out/SCORECARD.md"));
    assert_eq!(written.unwrap(), SCORECARD);
}

fn scorecard_harness_fails_when_the_score_step_printed_no_summary() {
    let (_root, out) = run_scorecard(&[("FAKE_NO_SUMMARY", "1")], &[], None, "Core\n");
    assert_eq!(out.code, 1, "{}{}", out.stdout, out.stderr);
    assert!(out.stderr.contains("the score step did not run"), "{}", out.stderr);
}

fn scorecard_harness_rejects_example_arguments_without_asking() {
    let (root, out) = run_scorecard(&[], &["alpha"], None, "Core\n");
    assert_eq!(out.code, 2, "{}{}", out.stdout, out.stderr);
    assert!(out.stderr.contains("usage: bin/scorecard-harness.sh [--out FILE]"), "{}", out.stderr);
    assert!(!fake_log(&root.path).lines().any(|line| line.starts_with("cli ")));
}

case_table! {
    scorecard_harness_asks_only_the_labelled_pairs_and_writes_the_scorecard,
    scorecard_harness_copies_a_sparse_example_as_a_sparse_checkout,
    scorecard_harness_refuses_a_sparse_path_the_example_lacks,
    scorecard_harness_writes_a_relative_out_under_the_folder_it_was_run_from,
    scorecard_harness_fails_when_the_score_step_printed_no_summary,
    scorecard_harness_rejects_example_arguments_without_asking,
}
