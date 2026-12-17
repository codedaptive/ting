// codechi:test rit
use super::*;
use ::shared::test_support::TempDir;
use crate::explore::session::*;

pub(super) fn diag() -> ExploreDiagnostics {
    ExploreDiagnostics::start(
        Some("json"),
        "q",
        "/repo",
        get_explore_output_budget(10),
        4,
        10,
    )
    .unwrap()
}
#[test]
fn off_is_no_instrument_and_sink_failure_cannot_fail_explore() {
    for s in [
        None,
        Some(""),
        Some("0"),
        Some("OFF"),
        Some(" false "),
        Some("no"),
    ] {
        assert!(
            ExploreDiagnostics::start(s, "q", "/repo", get_explore_output_budget(0), 4, 0)
                .is_none()
        );
    }
    let d = TempDir::new("explore-diag-sink");
    let path = d.path.to_str().unwrap();
    let diag =
        ExploreDiagnostics::start(Some(path), "q", "/repo", get_explore_output_budget(0), 4, 0)
            .unwrap();
    // A directory cannot be appended to: diagnostics remain observational.
    diag.emit(&diag.finish("unchanged", 9, 20, 0));
}
#[test]
fn records_delivery_separately_from_allocation_and_first_skip_wins() {
    let mut d = diag();
    d.note_candidate(
        "a.rs",
        ExploreCandidateMeta {
            rank: 1,
            score: 20.0,
            ..Default::default()
        },
    );
    d.note_candidate(
        "b.rs",
        ExploreCandidateMeta {
            rank: 2,
            score: 10.0,
            ..Default::default()
        },
    );
    d.record_render("a.rs", "whole-file", 50, false);
    d.record_render("b.rs", "clusters", 40, false);
    d.record_skip("unknown", "unreadable");
    let text = "**`a.rs`**\n```rust\n1\tx\n```";
    let r = d.build_report(text, 90, 80, 2);
    assert_eq!(r["envelope"]["sourceChars"], 3);
    assert_eq!(r["envelope"]["truncated"], true);
    assert_eq!(r["selection"]["filesInFinalOutput"], 1);
    assert_eq!(r["files"][1]["render"], "dropped");
    assert_eq!(r["files"][1]["clipped"], true);
    assert!(r.get("session").is_none());
    d.note_candidate("c.rs", Default::default());
    d.record_skip("c.rs", "unreadable");
    d.record_skip("c.rs", "max-files");
    let r = d.build_report(text, 90, 80, 2);
    assert_eq!(r["files"][2]["skipped"], "unreadable");
}
#[test]
fn session_metadata_is_optional_and_isolated_and_jsonl_is_parseable() {
    let mut s = ExploreSessionState::default();
    s.record(ExploreEmission {
        project_root: "/repo".into(),
        query: "q".into(),
        files: vec![ExploreFileEmission {
            path: "a.rs".into(),
            ranges: vec![ExploreLineRange { start: 1, end: 10 }],
            bytes: 30,
            fingerprint: None,
            ranges_truncated: false,
        }],
        source_bytes: 30,
        response_bytes: 100,
    });
    let dir = TempDir::new("explore-diagnostic-jsonl");
    let path = dir.join("diagnostic.jsonl");
    let mut d = ExploreDiagnostics::start(
        Some(path.to_str().unwrap()),
        "q",
        "/repo",
        get_explore_output_budget(1),
        4,
        1,
    )
    .unwrap();
    d.note_session(s.for_project("/repo").as_ref());
    d.emit(&d.finish("text", 4, 13000, 0));
    let text = std::fs::read_to_string(path).unwrap();
    let r: serde_json::Value = serde_json::from_str(text.trim()).unwrap();
    assert_eq!(r["session"]["callIndex"], 2);
    assert_eq!(r["session"]["priorResponseChars"], 100);
    assert_eq!(
        r["session"]["priorFiles"][0]["ranges"][0],
        serde_json::json!([1, 10])
    );
    assert!(diag()
        .build_report("", 0, 13000, 0)
        .get("session")
        .is_none());
}
#[test]
fn sizing_matches_every_fork_breakpoint_and_stays_inline() {
    for (n, total, files, per, gap) in [
        (0, 13000, 4, 3800, 7),
        (149, 13000, 4, 3800, 7),
        (150, 18000, 5, 3800, 8),
        (499, 18000, 5, 3800, 8),
        (500, 24000, 8, 6500, 12),
        (4999, 24000, 8, 6500, 12),
        (5000, 24000, 8, 7000, 15),
        (15000, 24000, 8, 7000, 15),
    ] {
        let b = get_explore_output_budget(n);
        assert_eq!(
            (
                b.max_output_chars,
                b.default_max_files,
                b.max_chars_per_file,
                b.gap_threshold
            ),
            (total, files, per, gap)
        );
        assert_eq!(b.include_relationships, n >= 500);
    }
    assert_eq!(
        [499, 500, 4999, 5000, 14999, 15000, 24999, 25000].map(get_explore_budget),
        [1, 2, 2, 3, 3, 4, 4, 5]
    );
}
