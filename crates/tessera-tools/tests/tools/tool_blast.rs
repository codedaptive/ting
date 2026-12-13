//! `blast` end to end: `BlastTool` over a real git repository and a real index, as the server calls it. Joins
//! `handle_blast`, tool-support's `changed_files` over `GitVcs` and its store adapter over the index `index_repo`
//! wrote. The expected texts are the fork's (blast/index.ts `runBlast`, render.ts `textReport`, extension.ts
//! `blastTool.handle` at 4fdda779).

use serde_json::json;

use crate::blast_repo::BlastRepo;

/// `core` spans L3-L5; its body is line 4. `pub mod` lines keep the dependents in their own folders.
const LIB_V1: &str = "pub mod app;\npub mod web;\npub fn core(x: u32) -> u32 {\n    x + 1\n}\n";
const LIB_V2: &str = "pub mod app;\npub mod web;\npub fn core(x: u32) -> u32 {\n    x + 2\n}\n";
const APP: &str = "pub fn caller_a() -> u32 {\n    crate::core(1)\n}\n";
const WEB: &str = "pub fn caller_b() -> u32 {\n    crate::core(2)\n}\n";
const CALLER_A: &str = "  calls ← caller_a (src/app/mod.rs:L1-L3) [depth 1]";
const CALLER_B: &str = "  calls ← caller_b (src/web/mod.rs:L1-L3) [depth 1]";

/// A repository whose first commit holds `core` and its two callers.
fn committed(label: &str) -> BlastRepo {
    let repo = BlastRepo::new(label);
    repo.write("src/lib.rs", LIB_V1);
    repo.write("src/app/mod.rs", APP);
    repo.write("src/web/mod.rs", WEB);
    repo.commit("one");
    repo
}

/// The first three lines of a text report.
fn head(text: &str) -> Vec<&str> {
    text.lines().take(3).collect()
}

mod history;
use history::*;

fn rit_an_unknown_base_answers_its_guidance() {
    let repo = committed("unknown-base");
    repo.index();
    assert_eq!(
        repo.blast_text(json!({"base": "no-such-branch"}), &[]),
        "✗ base ref \"no-such-branch\" is not in this checkout.\n  \
         In CI, fetch enough history for the merge base: actions/checkout with `fetch-depth: 0`."
    );
}

fn rit_a_project_outside_git_cannot_read_a_diff() {
    let repo = BlastRepo::plain("not-a-repo");
    repo.write("src/lib.rs", LIB_V1);
    let inside_git = std::process::Command::new("git")
        .args(["rev-parse", "--git-dir"])
        .current_dir(&repo.root)
        .stderr(std::process::Stdio::null())
        .output()
        .unwrap();
    assert!(!inside_git.status.success(), "the temp folder must not be inside a git repository");
    repo.index();
    let text = repo.blast_text(json!({}), &[]);
    assert!(text.starts_with("✗ could not read a diff in "), "{text}");
    assert!(text.ends_with("/repo — is this a git repository?"), "{text}");
}

fn rit_null_arguments_read_as_absent() {
    let repo = committed("nulls");
    repo.write("src/lib.rs", LIB_V2);
    repo.index();
    let nulls = json!({"base": null, "depth": null, "format": null, "strict": null});
    assert_eq!(repo.blast_text(nulls, &[]), repo.blast_text(json!({}), &[]));
}

fn rit_wrong_type_arguments_answer_guidance_not_errors() {
    let repo = committed("wrong-types");
    repo.index();
    let cases = [
        (json!({"base": 5}), "✗ base must be a git ref given as a string, e.g. \"origin/main\"."),
        (json!({"depth": true}), "✗ depth must be a positive number or \"all\"."),
        (json!({"format": 1}), "✗ format must be text, markdown or json."),
        (json!({"strict": "yes"}), "✗ strict must be true or false."),
    ];
    for (args, guidance) in cases {
        assert_eq!(repo.blast_text(args, &[]), guidance);
    }
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        rit_a_dirty_tree_is_blasted_against_head_and_reaches_both_callers,
        rit_a_clean_tree_blasts_heads_own_commit,
        rit_a_single_clean_commit_has_nothing_changed,
        rit_a_base_is_read_from_its_merge_base_not_its_tip,
        rit_an_unknown_base_answers_its_guidance,
        rit_a_project_outside_git_cannot_read_a_diff,
        rit_null_arguments_read_as_absent,
        rit_wrong_type_arguments_answer_guidance_not_errors,
    );
}
