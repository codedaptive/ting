// codechi:test zut
use ::store::location::DATABASE_FILENAME as DB;

use crate::done::overlay::judge_answers;

const OK: &str = "[]\n--- exit 0 ---\n";
const OPENER: &str = "crates/tool-support/src/project/open_indexed_project.rs:13";
const MERGED_VIEW: &str = "crates/index/src/overlay/sync_overlay.rs:87";

/// The nine queries, each answered `[]` with exit 0 on both sides, except the `changed` rows (name, worktree, fresh); a
/// name in `dropped` has no row.
fn answers(changed: &[(&str, &str, &str)], dropped: &[&str]) -> Vec<(String, String, String)> {
    let names = ["callees-g1", "callers-f2", "callers-g7", "impact-f1", "query-added", "query-dirty5", "query-f10",
        "query-f3", "query-h1"];
    let mut rows: Vec<(String, String, String)> = names
        .into_iter()
        .filter(|name| !dropped.contains(name))
        .map(|name| match changed.iter().find(|(changed, _, _)| *changed == name) {
            Some((_, worktree, fresh)) => (name.into(), worktree.to_string(), fresh.to_string()),
            None => (name.into(), OK.into(), OK.into()),
        })
        .collect();
    rows.extend(changed.iter().filter(|(name, _, _)| !names.contains(name)).map(|(n, w, f)| (n.to_string(), w.to_string(), f.to_string())));
    rows
}

#[test]
fn zut_judge_answers() {
    let failing = "--- stderr ---\nboom\n--- exit 1 ---\n";
    let two = r#"{"edges":[],"indexState":[{"folder":"/w/wt","revision":"abc","writes":1},{"folder":"/w/base","revision":"def","writes":2}]}
--- exit 0 ---
"#;
    let one = r#"{"edges":[],"indexState":[{"folder":"/w/fresh","revision":"fff","writes":3}]}
--- exit 0 ---
"#;
    let edge = r#"{"edges":[{"source":"g2","target":"f2"}],"indexState":[{"folder":"/w/fresh","revision":"fff","writes":3}]}
--- exit 0 ---
"#;
    let complete = r#"{"edges":[],"completeness":{"complete":true,"reasons":[]},"indexState":[{"folder":"/w/wt","revision":"abc","writes":1},{"folder":"/w/base","revision":"def","writes":2}]}
--- exit 0 ---
"#;
    let incomplete = r#"{"edges":[],"completeness":{"complete":false,"reasons":[{"kind":"unresolved","detail":"1 unresolved reference named f2"}]},"indexState":[{"folder":"/w/fresh","revision":"fff","writes":3}]}
--- exit 0 ---
"#;
    let pass1 = (true, "9 of 9 worktree answers exit 0; failed: []; missing: []; unexpected: []", "tools", OPENER);
    let pass2 = (true, "9 of 9 worktree answers equal the fresh index's; differing: []; missing: []; unexpected: []", "tools", OPENER);
    let differs = (false, "8 of 9 worktree answers equal the fresh index's; differing: [callers-f2 (answers differ: crates/index/src/overlay/sync_overlay.rs:87)]; missing: []; unexpected: []", "sync", MERGED_VIEW);
    let overlay_refused = format!("--- stderr ---\n✗ Search failed: the index at /w/wt/.ccting/{DB} is an overlay\nmore\n--- exit 1 ---\n");
    let overlay_failed = format!("8 of 9 worktree answers exit 0; failed: [query-h1 (--- exit 1 --- ✗ Search failed: the index at <root>/.ccting/{DB} is an overlay)]; missing: []; unexpected: []");
    let mut failed = Vec::new();
    for (case, answers, want) in [
        ("roots normalised", answers(&[("callers-f2", "g2 /w/wt/src/m2.rs\n--- exit 0 ---\n", "g2 /w/fresh/src/m2.rs\n--- exit 0 ---\n")], &[]), [pass1, pass2]),
        ("footer only", answers(&[("callers-f2", two, one)], &[]), [pass1, pass2]),
        ("missing edge", answers(&[("callers-f2", two, edge)], &[]), [pass1, differs]),
        (
            "callers compares indexPath",
            answers(
                &[(
                    "callers-f2",
                    "{\"indexPath\":\"a\"}\n--- exit 0 ---\n",
                    "{\"indexPath\":\"b\"}\n--- exit 0 ---\n",
                )],
                &[],
            ),
            [pass1, differs],
        ),
        ("completeness differs", answers(&[("callers-f2", complete, incomplete)], &[]), [pass1, differs]),
        ("first failure site", answers(&[("callers-f2", "[1]\n--- exit 0 ---\n", "[2]\n--- exit 0 ---\n"),
            ("impact-f1", OK, failing), ("query-h1", overlay_refused.as_str(), OK)], &[]),
            [(false, overlay_failed.as_str(), "tools", OPENER),
             (false, "6 of 9 worktree answers equal the fresh index's; differing: [callers-f2 (answers differ: crates/index/src/overlay/sync_overlay.rs:87); impact-f1 (fresh exit is not 0: crates/tool-support/src/project/indexed_project_open.rs:18); query-h1 (worktree exit is not 0: crates/tool-support/src/project/open_indexed_project.rs:13)]; missing: []; unexpected: []", "sync", MERGED_VIEW)]),
        ("missing and unexpected", answers(&[("query-extra", OK, OK)], &["callers-g7"]),
            [(false, "9 of 9 worktree answers exit 0; failed: []; missing: [callers-g7]; unexpected: [query-extra]", "tools", OPENER),
             (false, "9 of 9 worktree answers equal the fresh index's; differing: []; missing: [callers-g7]; unexpected: [query-extra]", "tools", OPENER)]),
        ("equal failures", answers(&[("query-f3", failing, failing)], &[]),
            [(false, "8 of 9 worktree answers exit 0; failed: [query-f3 (--- exit 1 --- boom)]; missing: []; unexpected: []", "tools", OPENER),
             (false, "8 of 9 worktree answers equal the fresh index's; differing: [query-f3 (worktree exit is not 0: crates/tool-support/src/project/open_indexed_project.rs:13)]; missing: []; unexpected: []", "tools", OPENER)]),
    ] {
        if std::panic::catch_unwind(|| {
            let got = judge_answers(&answers, "/w/wt", "/w/fresh");
            let got: Vec<_> = got.iter().map(|a| (a.id.as_str(), a.pass, a.evidence.as_str(), a.owner.as_str(), a.site.as_str())).collect();
            let want: Vec<_> = ["6b1", "6b2"].into_iter().zip(want).map(|(id, (pass, evidence, owner, site))| (id, pass, evidence, owner, site)).collect();
            assert_eq!(got, want, "{case}");
        }).is_err() { failed.push(case); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
