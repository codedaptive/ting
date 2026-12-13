use super::*;

#[test]
fn ties_follow_name_order_and_zero_rows_are_hidden() {
    let mut f = facts();
    f.nodes_by_kind = vec![("alpha".into(), 2), ("beta".into(), 2), ("zero".into(), 0)];
    f.files_by_language = vec![("ada".into(), 1), ("rust".into(), 1), ("zero".into(), 0)];
    let out = render(&f);
    assert!(out.contains("Nodes by Kind:\n  alpha           2\n  beta            2\n\n"), "{out}");
    assert!(out.contains("Files by Language:\n  ada             1\n  rust            1\n\n"), "{out}");
    assert!(!out.contains("zero"));
}

#[test]
fn rit_mismatch_warns_which_worktree_owns_the_index() {
    let mut f = facts();
    f.mismatch = Some(repo_state_worktrees::WorktreeIndexMismatch { worktree_root: "/work".into(), index_root: "/repo".into() });
    assert!(render(&f).contains(&format!(concat!(
        "⚠ This Ting index belongs to a different git working tree.\n",
        "  Running in: /work\n  Index from: /repo\n",
        "Results reflect that tree's code (often a different branch), not this worktree — symbols changed only here ",
        "are missing. Run \"{} init -i\" in this worktree for a worktree-local index.\n"
    ), PROGRAM_NAME)));
}

#[test]
fn no_sidecar_has_explicit_limited_search_label() {
    let mut f = facts(); f.search_sidecar = false;
    assert!(render(&f).contains("  Backend:   PersistenceKit (SQLite) — full WAL, no search sidecar (LIKE and fuzzy search only)\n"));
}

#[test]
fn unfinished_layers_print_the_completeness_line_in_place_of_up_to_date() {
    let incomplete_line = "⚠ May be missing edges: the index's last build or sync did not finish\n";
    let pending = format!("Pending Changes:\n  Added:     3 files\nℹ Run \"{PROGRAM_NAME} sync\" to update the index\n");
    for (name, completion, added, rebuild, end) in [
        ("incomplete, no changes", IndexCompletion::Incomplete, 0, false, format!("{incomplete_line}\nIndex: abc write 4\n")),
        ("unrecorded, no changes", IndexCompletion::Unrecorded, 0, false, format!("{incomplete_line}\nIndex: abc write 4\n")),
        ("incomplete, pending changes", IndexCompletion::Incomplete, 3, false, format!("{incomplete_line}{pending}\nIndex: abc write 4\n")),
        (
            "incomplete, rebuild in progress",
            IndexCompletion::Incomplete,
            3,
            true,
            "⚠ May be missing edges: the index's last build or sync did not finish\n\nIndex: abc write 4\n".to_string(),
        ),
    ] {
        let mut f = facts();
        f.layer_states[0].completion = completion;
        f.changes.added = added;
        f.rebuild_in_progress = rebuild;
        let out = render(&f);
        assert!(out.ends_with(&format!("Files by Language:\n  rust            2\n\n{end}")), "{name}: {out}");
        assert!(!out.contains("Index is up to date"), "{name}: {out}");
    }
}
