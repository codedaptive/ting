use super::*;

pub(super) fn rit_a_dirty_tree_is_blasted_against_head_and_reaches_both_callers() {
    let repo = committed("dirty");
    repo.write("src/lib.rs", LIB_V2);
    repo.index();
    let text = repo.blast_text(json!({}), &[]);
    assert_eq!(
        head(&text),
        [
            "blast radius — working tree vs HEAD (depth 2)",
            "  changed: 1 file in 1 area, 1 seed symbol",
            "  impacted: 2 symbols in 2 areas",
        ],
        "{text}"
    );
    assert!(text.contains(CALLER_A) && text.contains(CALLER_B), "{text}");
}

pub(super) fn rit_a_clean_tree_blasts_heads_own_commit() {
    let repo = committed("clean");
    repo.write("src/lib.rs", LIB_V2);
    repo.commit("two");
    repo.index();
    let text = repo.blast_text(json!({}), &[]);
    assert_eq!(text.lines().next(), Some("blast radius — HEAD~1...HEAD (depth 2)"), "{text}");
    assert!(text.contains(CALLER_A) && text.contains(CALLER_B), "{text}");
}

pub(super) fn rit_a_single_clean_commit_has_nothing_changed() {
    let repo = committed("single");
    repo.index();
    assert_eq!(
        repo.blast_text(json!({}), &[]),
        "blast radius — working tree vs HEAD (depth 2)\n  changed: 0 files in 0 areas, 0 seed symbols\n  \
         impacted: 0 symbols in 0 areas\n\nno indexed dependents outside the changed files themselves\n\nIndex: no revision write 1"
    );
}

pub(super) fn rit_a_base_is_read_from_its_merge_base_not_its_tip() {
    let repo = committed("base");
    repo.git(&["checkout", "-q", "-b", "feature"]);
    repo.write("src/lib.rs", LIB_V2);
    repo.commit("feature edits core");
    repo.git(&["checkout", "-q", "main"]);
    repo.write("src/web/mod.rs", &format!("{WEB}// main moved on\n"));
    repo.commit("main edits web");
    repo.git(&["checkout", "-q", "feature"]);
    repo.index();
    let text = repo.blast_text(json!({"base": "main"}), &[]);
    // main's later edit to src/web/mod.rs is not this branch's: only src/lib.rs is changed.
    assert_eq!(
        head(&text),
        [
            "blast radius — main...HEAD (depth 2)",
            "  changed: 1 file in 1 area, 1 seed symbol",
            "  impacted: 2 symbols in 2 areas",
        ],
        "{text}"
    );
    repo.write("src/app/mod.rs", &format!("{APP}// not committed\n"));
    let text = repo.blast_text(json!({"base": "main"}), &[]);
    assert_eq!(text.lines().next(), Some("blast radius — main...HEAD plus uncommitted changes (depth 2)"), "{text}");
}
