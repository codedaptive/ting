// codechi:test rit
use super::render_status_text::render_status_text;
use super::status_facts::StatusFacts;
use super::status_part::StatusPart;
use cli_support::{Glyphs, ANSI_COLORS, PLAIN_COLORS, UNICODE_GLYPHS};
use repo_state::PendingChangeCounts;
use shared::PROGRAM_NAME;
use store::{IndexCompletion, LayerId, LayerState};

pub(super) fn layer(db: &str, revision: Option<&str>, writes: u64) -> LayerState {
    LayerState {
        layer: LayerId::new(db),
        recorded_revision: revision.map(str::to_string),
        writes,
        completion: IndexCompletion::Complete,
        origin: None,
    }
}

pub(super) fn facts() -> StatusFacts {
    StatusFacts {
        project_path: "/repo".into(), index_path: "/repo/.ccting".into(),
        files: 2, nodes: 3, edges: 4, pending_refs: 0,
        db_bytes: 1_048_576, wal_bytes: 0, wal_heal_threshold: 2_097_152,
        last_indexed_ms: None,
        nodes_by_kind: vec![("function".into(), 3)],
        files_by_language: vec![("rust".into(), 2)],
        changes: PendingChangeCounts::default(), search_sidecar_present: true,
        rebuild_in_progress: false, mismatch: None, current_extraction_version: 28,
        version: "1.6.2".into(), store_format: Some(15),
        layer_states: vec![layer("/repo/.ccting/ccting.db", Some("abc"), 4)],
        ..Default::default()
    }
}

fn render(f: &StatusFacts) -> String {
    let mut out = Vec::new();
    let g = Glyphs { colors: PLAIN_COLORS, ..UNICODE_GLYPHS };
    render_status_text(f, false, &g, &mut out).unwrap();
    String::from_utf8(out).unwrap()
}

#[test]
fn zut_status_lineage_text() {
    use super::status_lineage_of_tests::moving_pin;
    use ::server_core::projects::StatusLineageRead;

    for (lineage, late, expected, unread) in [
        (Some(moving_pin()), vec![], Some("Graph main: newest aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa at aaaaaaa published; in progress bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb at bbbbbbb publishing; pinned cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc at ccccccc"), None),
        (Some(StatusLineageRead::NotRead), vec![], Some("**Lineage:** not read (no registry, another format, or busy)"), None),
        (Some(StatusLineageRead::Read(vec![])), vec![], None, None),
        (None, vec![StatusPart::Lineage], None, Some("lineage")),
    ] {
        let mut f = facts();
        f.lineage = lineage;
        f.not_read_in_time = late;
        let text = render(&f);
        let section = text.lines().find(|line| line.starts_with("Graph ") || line.starts_with("**Lineage:**"));
        assert_eq!(section, expected, "{text}");
        let missing = text.lines().find_map(|line| line.split_once("Not read in time: ").map(|(_, names)| names));
        assert_eq!(missing, unread, "{text}");
    }
}

#[test]
fn zut_status_text_prints_the_store_format_above_the_index_line() {
    for (recorded, expected) in [
        (Some(15), "Format:  15"),
        (Some(12), "Format:  12 (this binary 15)"),
        (None, "Format:  unknown"),
    ] {
        let text = render(&StatusFacts { store_format: recorded, ..facts() });
        assert!(text.ends_with(&format!("\n\n{expected}\nIndex: abc write 4\n")), "{recorded:?}: {text}");
    }
}

#[test]
fn render_status_text_unread_parts() {
    for (parts, line, counts, changes) in [
        (vec![], None, false, false),
        (vec![StatusPart::Counts], Some("Not read in time: counts"), true, false),
        (vec![StatusPart::Changes], Some("Not read in time: changes on disk"), false, true),
        (vec![StatusPart::Counts, StatusPart::Changes], Some("Not read in time: counts, changes on disk"), true, true),
        (vec![StatusPart::Files, StatusPart::LayerBuild, StatusPart::IndexSync], Some("Not read in time: file health, layer build, index sync"), false, false),
    ] {
        let mut f = facts();
        f.not_read_in_time = parts;
        let out = render(&f);
        assert_eq!(out.lines().filter(|line| line.contains("Not read in time:")).count(), usize::from(line.is_some()), "{out}");
        if let Some(line) = line { assert!(out.lines().any(|actual| actual.contains(line)), "{out}"); }
        if counts {
            for absent in ["  Files:", "  Nodes:", "  Edges:", "Nodes by Kind:", "Files by Language:"] { assert!(!out.contains(absent), "{absent}: {out}"); }
        }
        if changes { assert!(!out.contains("Pending Changes:"), "{out}"); }
        if counts || changes { assert!(!out.contains("Index is up to date"), "{out}"); }
    }
}

#[test]
fn rit_golden_statistics_have_literal_fork_lines() {
    let mut f = facts();
    f.project_path = "<RUN>/repo".into();
    f.files = 2853; f.nodes = 71913; f.edges = 235726;
    f.nodes_by_kind = vec![
        ("class".into(), 934), ("constant".into(), 2530), ("enum".into(), 1340),
        ("enum_member".into(), 4258), ("field".into(), 7794), ("file".into(), 2840),
        ("function".into(), 11518), ("import".into(), 11727), ("interface".into(), 91),
        ("method".into(), 22149), ("property".into(), 968), ("struct".into(), 4037),
        ("trait".into(), 46), ("type_alias".into(), 182), ("variable".into(), 1499),
    ];
    f.files_by_language = vec![
        ("c".into(), 2), ("cpp".into(), 1), ("javascript".into(), 6),
        ("python".into(), 27), ("ruby".into(), 1), ("rust".into(), 869),
        ("swift".into(), 1934), ("xml".into(), 1), ("yaml".into(), 12),
    ];
    assert_eq!(render(&f), concat!(
        "\nTing Status\n\nProject: <RUN>/repo\n\nIndex Statistics:\n",
        "  Files:     2,853\n  Nodes:     71,913\n  Edges:     235,726\n",
        "  DB Size:   1.00 MB\n  Backend:   PersistenceKit (SQLite) — full WAL + search sidecar\n",
        "  Journal:   wal\n\nNodes by Kind:\n",
        "  method          22,149\n  import          11,727\n  function        11,518\n",
        "  field           7,794\n  enum_member     4,258\n  struct          4,037\n",
        "  file            2,840\n  constant        2,530\n  variable        1,499\n",
        "  enum            1,340\n  property        968\n  class           934\n",
        "  type_alias      182\n  interface       91\n  trait           46\n\n",
        "Files by Language:\n  swift           1,934\n  rust            869\n",
        "  python          27\n  yaml            12\n  javascript      6\n  c               2\n",
        "  cpp             1\n  ruby            1\n  xml             1\n\n✓ Index is up to date\n\n",
        "Format:  15\nIndex: abc write 4\n"
    ));
}

#[test]
fn oversized_wal_requires_exceeding_both_database_and_threshold() {
    let mut f = facts();
    for (db, threshold, wal, warns) in [
        (4_194_304, 2_097_152, 4_194_304, false),
        (4_194_304, 2_097_152, 4_194_305, true),
        (1_048_576, 2_097_152, 2_097_152, false),
        (1_048_576, 2_097_152, 2_097_153, true),
    ] {
        f.db_bytes = db; f.wal_heal_threshold = threshold; f.wal_bytes = wal;
        let out = render(&f);
        assert!(out.contains("  WAL Size:  "), "{out}");
        assert_eq!(out.contains(&format!("⚠ The write-ahead log is larger than the database — killed sessions left it behind. The next \"{PROGRAM_NAME} sync\" reclaims it; if it persists after that, another live Ting process is holding it.\n")), warns, "{out}");
    }
}

#[test]
fn rit_server_cli_status_ansi_colours_titles_project_backend_journal_and_wal() {
    let g = Glyphs { colors: ANSI_COLORS, ..UNICODE_GLYPHS };
    for (wal_bytes, wal_line) in [
        (1_048_576, "  WAL Size:  1.00 MB\n"),
        (3_145_728, "  WAL Size:  \x1b[33m3.00 MB\x1b[0m\n"),
    ] {
        let mut f = facts();
        f.wal_bytes = wal_bytes;
        let mut out = Vec::new();
        render_status_text(&f, false, &g, &mut out).unwrap();
        let out = String::from_utf8(out).unwrap();
        assert!(out.contains("\n\x1b[1mTing Status\x1b[0m\n\n\x1b[36mProject:\x1b[0m /repo\n"), "{out:?}");
        assert!(out.contains("\x1b[1mIndex Statistics:\x1b[0m\n"), "{out:?}");
        assert!(out.contains(wal_line), "{out:?}");
        assert!(out.contains("  Backend:   \x1b[32mPersistenceKit (SQLite) — full WAL + search sidecar\x1b[0m\n"), "{out:?}");
        assert!(out.contains("  Journal:   \x1b[32mwal\x1b[0m\n"), "{out:?}");
    }
}

#[test]
fn zero_wal_has_no_wal_line() {
    assert!(!render(&facts()).contains("WAL Size:"));
}

#[test]
fn rit_rebuild_suppresses_wal_and_pending_reference_warnings_and_stops_after_languages() {
    let mut f = facts();
    f.rebuild_in_progress = true; f.pending_refs = 12; f.wal_bytes = 3_145_728;
    f.changes.added = 3;
    let out = render(&f);
    assert!(out.contains(&format!("⚠ An index rebuild (\"{PROGRAM_NAME} index\") is running in another process — the statistics below are a snapshot of it.\n")));
    assert!(out.contains("  WAL Size:  3.00 MB\n"));
    assert!(!out.contains("write-ahead log is larger"));
    assert!(!out.contains("references from an interrupted run"));
    assert!(out.ends_with("Files by Language:\n  rust            2\n\nFormat:  15\nIndex: abc write 4\n"), "{out}");
    assert!(!out.contains("Pending Changes:"));
    assert!(!out.contains("Index is up to date"));
}

#[test]
fn pending_references_at_rest_are_reported() {
    let mut f = facts(); f.pending_refs = 1234;
    let out = render(&f);
    assert!(out.contains("⚠ 1,234 references from an interrupted run wait for resolution; a sync is queued or running to finish them.\n"), "{out}");
    assert!(!out.contains("Index is up to date"), "{out}");
    assert!(!out.contains("to resolve them"), "{out}");
    assert!(!out.contains(&format!("Run \"{PROGRAM_NAME} sync\" to resolve")), "{out}");
}

#[test]
fn pending_changes_show_nonzero_unformatted_counts_and_sync_advice() {
    let mut f = facts(); f.changes = PendingChangeCounts { added: 1234, modified: 0, removed: 2 };
    let out = render(&f);
    assert!(out.ends_with(&format!("Pending Changes:\n  Added:     1234 files\n  Removed:   2 files\nℹ Run \"{PROGRAM_NAME} sync\" to update the index\n\nFormat:  15\nIndex: abc write 4\n")), "{out}");
    assert!(!out.contains("Modified:"));
    assert!(!out.contains("Index is up to date"));
}

#[test]
fn zero_changes_show_up_to_date_and_the_index_lines_end_the_report() {
    for (name, states, end) in [
        ("one layer", vec![layer("/repo/.ccting/ccting.db", Some("abc"), 4)], "\n\nFormat:  15\nIndex: abc write 4\n"),
        (
            "two layers, top first",
            vec![layer("/wt/.ccting/ccting.db", Some("def"), 2), layer("/repo/.ccting/ccting.db", Some("abc"), 7)],
            "\n\nFormat:  15\nIndex: def write 2\nIndex: abc write 7\n",
        ),
        ("empty revision", vec![layer("/repo/.ccting/ccting.db", Some(""), 0)], "\n\nFormat:  15\nIndex: no revision write 0\n"),
        ("no revision", vec![layer("/repo/.ccting/ccting.db", None, 3)], "\n\nFormat:  15\nIndex: no revision write 3\n"),
    ] {
        let mut f = facts();
        f.layer_states = states;
        let out = render(&f);
        assert!(out.ends_with(&format!("✓ Index is up to date{end}")), "{name}: {out}");
    }
}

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
    f.mismatch = Some(repo_state::WorktreeIndexMismatch { worktree_root: "/work".into(), index_root: "/repo".into() });
    assert!(render(&f).contains(&format!(concat!(
        "⚠ This Ting index belongs to a different git working tree.\n",
        "  Running in: /work\n  Index from: /repo\n",
        "Results reflect that tree's code (often a different branch), not this worktree — symbols changed only here ",
        "are missing. Run \"{} init -i\" in this worktree for a worktree-local index.\n"
    ), PROGRAM_NAME)));
}

#[test]
fn no_sidecar_has_explicit_limited_search_label() {
    let mut f = facts(); f.search_sidecar_present = false;
    assert!(render(&f).contains("  Backend:   PersistenceKit (SQLite) — full WAL, no search sidecar (LIKE and fuzzy search only)\n"));
}

#[test]
fn unfinished_layers_print_the_completeness_line_in_place_of_up_to_date() {
    let incomplete_line = "⚠ May be missing edges: the index's last build or sync did not finish in /repo, and a sync is finishing it\n";
    let pending = format!("Pending Changes:\n  Added:     3 files\nℹ Run \"{PROGRAM_NAME} sync\" to update the index\n");
    for (name, completion, waiting, pending_refs, added, rebuild, end) in [
        ("incomplete, no changes", IndexCompletion::Incomplete, 0, 0, 0, false, format!("{incomplete_line}\nFormat:  15\nIndex: abc write 4\n")),
        ("unrecorded, no changes", IndexCompletion::Unrecorded, 0, 0, 0, false, format!("{incomplete_line}\nFormat:  15\nIndex: abc write 4\n")),
        ("incomplete, two waiting", IndexCompletion::Incomplete, 2, 0, 0, false, "⚠ May be missing edges: the index's last build or sync did not finish in /repo, and a sync is finishing it: 2 references wait for resolution\n\nFormat:  15\nIndex: abc write 4\n".to_string()),
        ("incomplete, pending refs", IndexCompletion::Incomplete, 2, 2, 0, false,
            "⚠ May be missing edges: the index's last build or sync did not finish in /repo, and a sync is finishing it: 2 references wait for resolution\n\nFormat:  15\nIndex: abc write 4\n".to_string()),
        ("complete top, unfinished base", IndexCompletion::Complete, 0, 5, 0, false,
            "⚠ May be missing edges: the index's last build or sync did not finish in /base, and a sync is finishing it: 5 references wait for resolution\n\nFormat:  15\nIndex: abc write 4\nIndex: def write 2\n".to_string()),
        ("incomplete, pending changes", IndexCompletion::Incomplete, 0, 0, 3, false, format!("{incomplete_line}{pending}\nFormat:  15\nIndex: abc write 4\n")),
        (
            "incomplete, rebuild in progress",
            IndexCompletion::Incomplete,
            0,
            0,
            3,
            true,
            "⚠ May be missing edges: the index's last build or sync did not finish in /repo, and a sync is finishing it\n\nFormat:  15\nIndex: abc write 4\n".to_string(),
        ),
    ] {
        let mut f = facts();
        f.layer_states[0].completion = completion;
        if completion == IndexCompletion::Complete {
            f.layer_states.push(LayerState {
                completion: IndexCompletion::Incomplete,
                ..layer("/base/.ccting/ccting.db", Some("def"), 2)
            });
        }
        f.waiting_references = waiting;
        f.pending_refs = pending_refs;
        f.changes.added = added;
        f.rebuild_in_progress = rebuild;
        let out = render(&f);
        assert!(!out.contains("interrupted run"), "{name}: {out}");
        assert!(out.ends_with(&format!("Files by Language:\n  rust            2\n\n{end}")), "{name}: {out}");
        assert!(!out.contains("Index is up to date"), "{name}: {out}");
    }
}
