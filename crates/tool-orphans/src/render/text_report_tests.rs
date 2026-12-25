// codechi:test rit
use crate::render::{text_report, TEXT_EVIDENCE_CAP};
use crate::report::{Excluded, GuessEdge, GuessedEntry, MentionEvidence, OrphanEntry, OrphansOutput, OrphansReport, UnresolvedEvidence};
use store::{IndexCompletion, LayerId, LayerState};
use tool_support::completeness::{Completeness, CompletenessReason, ReasonKind};

fn golden_output(basis: &str, merge_base: &str, added: usize, tests: usize) -> OrphansOutput {
    OrphansOutput {
        basis: basis.into(), merge_base: merge_base.into(),
        report: OrphansReport { added, orphans: vec![], guessed: vec![], excluded: Excluded { test: tests, implementation: 0, constructor: 0, entry: 0 }, pre_image_unread: 0, search_unread: 0, unresolved_refs: 0 },
        completeness: Completeness::default(),
        index_state: vec![],
        stale_files: vec![],
    }
}

#[test]
fn base_text_golden() {
    let out = golden_output("df3fc8295...HEAD", "df3fc82950efc58845d02ebd864e6bc5e9772db9", 46, 27);
    assert_eq!(text_report(&out), "orphans — df3fc8295...HEAD (merge base df3fc82)\n\nsymbols with no callers found (0)\n\nsymbols with no callers found unless the guess is right (0)\n\nexcluded: test 27, implementation 0, constructor 0, entry 0\nadded symbols: 46\nchecked: functions, methods and types; variables, constants and fields are not (their reads are under-edged)\nComplete.\n");
}

#[test]
fn older_base_text_golden() {
    let out = golden_output("327bdf570...HEAD", "327bdf5700123456789012345678901234567890", 13, 7);
    assert_eq!(text_report(&out), "orphans — 327bdf570...HEAD (merge base 327bdf5)\n\nsymbols with no callers found (0)\n\nsymbols with no callers found unless the guess is right (0)\n\nexcluded: test 7, implementation 0, constructor 0, entry 0\nadded symbols: 13\nchecked: functions, methods and types; variables, constants and fields are not (their reads are under-edged)\nComplete.\n");
}

#[test]
fn stale_lines_sit_between_completeness_and_index_lines() {
    let state = LayerState { layer: LayerId::new("/repo/.ccting/ccting.db"), recorded_revision: Some("rev".into()), writes: 2, completion: IndexCompletion::Complete, origin: None };
    let head = "orphans — main...HEAD (merge base 1234567)\n\nsymbols with no callers found (0)\n\nsymbols with no callers found unless the guess is right (0)\n\nexcluded: test 0, implementation 0, constructor 0, entry 0\nadded symbols: 0\nchecked: functions, methods and types; variables, constants and fields are not (their reads are under-edged)\nComplete.\n";
    let rows: [(&str, Vec<String>, Vec<LayerState>, &str); 4] = [
        ("neither", vec![], vec![], ""),
        ("index only", vec![], vec![state.clone()], "Index: rev write 2\n"),
        ("stale only", vec!["src/a.rs".into()], vec![], "Stale: src/a.rs\n"),
        ("stale then index", vec!["src/a.rs".into(), "src/b.rs".into()], vec![state], "Stale: src/a.rs\nStale: src/b.rs\nIndex: rev write 2\n"),
    ];
    for (label, stale_files, index_state, tail) in rows {
        let out = OrphansOutput { stale_files, index_state, ..golden_output("main...HEAD", "123456789", 0, 0) };
        assert_eq!(text_report(&out), format!("{head}{tail}"), "{label}");
    }
}

#[test]
fn evidence_is_capped_unread_warnings_follow_their_sections_and_completeness_is_last() {
    assert_eq!(TEXT_EVIDENCE_CAP, 3);
    let entry = OrphanEntry { id: "a".into(), name: "unused".into(), kind: "function".into(), path: "src/a.rs".into(), span: "L1-L3".into(), external_conformances: Some(vec!["Display".into(), "Debug".into()]) };
    let edge = GuessEdge { source: "s".into(), source_name: "caller".into(), source_path: "src/c.rs".into(), line: 9, kind: "calls".into(), type_qualified: false, resolved_by: Some("exact-match".into()), confidence: Some(0.4) };
    let unresolved = UnresolvedEvidence { name: "unused".into(), kind: "call".into(), path: "src/u.rs".into(), line: 4 };
    let mention = MentionEvidence { path: "src/m.rs".into(), line: 8 };
    let out = OrphansOutput { basis: "main...HEAD".into(), merge_base: "123456789".into(), report: OrphansReport {
        added: 2, orphans: vec![entry.clone()], guessed: vec![GuessedEntry { entry, edges: vec![edge; 4], unresolved: vec![unresolved; 4], mentions: vec![mention; 4], edge_count: 5, unresolved_count: 6, mention_count: 7 }], excluded: Excluded { test: 1, implementation: 2, constructor: 3, entry: 4 }, pre_image_unread: 2, search_unread: 1, unresolved_refs: 0,
    }, completeness: Completeness { reasons: vec![CompletenessReason { kind: ReasonKind::NotIndexed, detail: "1 file not in the index".into() }], data_files: 0 }, index_state: vec![], stale_files: vec![] };
    assert_eq!(text_report(&out), concat!(
        "orphans — main...HEAD (merge base 1234567)\n\n",
        "symbols with no callers found (1)\n  src/a.rs:1-3  function  unused  (type conforms to Display, Debug)\n",
        "text search could not read 1 indexed file(s); a mention there would be missed\n\n",
        "symbols with no callers found unless the guess is right (1)\n  src/a.rs:1-3  function  unused  (type conforms to Display, Debug)\n",
        "      edge       ← calls from caller  src/c.rs:9  (exact-match, confidence 0.4)\n",
        "      edge       ← calls from caller  src/c.rs:9  (exact-match, confidence 0.4)\n",
        "      edge       ← calls from caller  src/c.rs:9  (exact-match, confidence 0.4)\n",
        "      edge       +2 more\n",
        "      unresolved ← call unused  src/u.rs:4\n      unresolved ← call unused  src/u.rs:4\n      unresolved ← call unused  src/u.rs:4\n      unresolved +3 more\n",
        "      mention    src/m.rs:8\n      mention    src/m.rs:8\n      mention    src/m.rs:8\n      mention    +4 more\n\n",
        "excluded: test 1, implementation 2, constructor 3, entry 4\nadded symbols: 2\n",
        "pre-image unread: 2 file(s); their symbols were taken as added by changed line alone (every symbol, in a file git reported no changed lines for)\n",
        "checked: functions, methods and types; variables, constants and fields are not (their reads are under-edged)\n",
        "May be missing edges: 1 file not in the index\n"
    ));
}

#[test]
fn null_evidence_and_integral_confidence_render_like_javascript() {
    let entry = OrphanEntry { id: "x".into(), name: "x".into(), kind: "method".into(), path: "x.rs".into(), span: "unknown".into(), external_conformances: Some(vec![]) };
    let edge = GuessEdge { source: "s".into(), source_name: "a".into(), source_path: "a.rs".into(), line: 2, kind: "calls".into(), type_qualified: false, resolved_by: None, confidence: None };
    let mut other = edge.clone(); other.confidence = Some(1.0);
    let out = OrphansOutput { basis: "b".into(), merge_base: "abcdefg".into(), report: OrphansReport { added: 1, orphans: vec![], guessed: vec![GuessedEntry { entry, edges: vec![edge, other], unresolved: vec![], mentions: vec![], edge_count: 2, unresolved_count: 0, mention_count: 0 }], excluded: Excluded { test: 0, implementation: 0, constructor: 0, entry: 0 }, pre_image_unread: 0, search_unread: 0, unresolved_refs: 0 }, completeness: Completeness::default(), index_state: vec![], stale_files: vec![] };
    assert_eq!(text_report(&out), "orphans — b (merge base abcdefg)\n\nsymbols with no callers found (0)\n\nsymbols with no callers found unless the guess is right (1)\n  x.rs:unknown  method  x\n      edge       ← calls from a  a.rs:2  (no resolvedBy)\n      edge       ← calls from a  a.rs:2  (no resolvedBy, confidence 1)\n\nexcluded: test 0, implementation 0, constructor 0, entry 0\nadded symbols: 1\nchecked: functions, methods and types; variables, constants and fields are not (their reads are under-edged)\nComplete.\n");
}
