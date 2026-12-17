// codechi:test zit
use super::*;

fn sample() -> Suspect {
    Suspect {
        target_id: "t".into(), target_name: "append".into(), target_qualified_name: "InMemoryAuditLog::append".into(),
        target_kind: "method".into(), target_file: "packages/kits/PersistenceKit/Sources/PersistenceKitInMemory/InMemoryAuditLog.swift".into(),
        target_line: 27, language: "swift".into(),
        flags: vec![SuspectFlag::StdCollision, SuspectFlag::MissingImport, SuspectFlag::SeveralDefinitions, SuspectFlag::LowConfidence],
        definitions: 24, score: 10, edge_count: 41,
        edges: vec![SuspectEdge {
            caller_id: "c".into(), caller_name: "appendSensitivityAuditEntry".into(),
            caller_file: "packages/kits/GeniusLocusKit/Sources/GeniusLocusKit/Verbs/SensitivityAuditVerbs.swift".into(),
            line: Some(215), ref_name: Some("append".into()), resolved_by: "exact-match".into(), confidence: 0.7,
            flags: vec![SuspectFlag::LowConfidence],
        }],
    }
}

#[test]
fn empty_report_has_exact_text() {
    assert_eq!(format_suspects(&[]), "No suspect call edges.");
}

// The rank line and edge line are copied from the fork's output in
// crates/tessera/tests/parity/golden/fork/suspects/top5-edges2.txt (lines 2 and 3).
#[test]
fn report_matches_fork_golden_rank_and_edge_lines() {
    assert_eq!(format_suspects(&[sample()]), concat!(
        "1 suspect targets (41 call edges)\n",
        "1. [score 10] InMemoryAuditLog::append  packages/kits/PersistenceKit/Sources/PersistenceKitInMemory/InMemoryAuditLog.swift:27  41 call(s)  std-collision, missing-import, several-definitions, low-confidence  defs=24\n",
        "    appendSensitivityAuditEntry  packages/kits/GeniusLocusKit/Sources/GeniusLocusKit/Verbs/SensitivityAuditVerbs.swift:215  append  exact-match 0.7"
    ));
}

#[test]
fn report_prints_unknown_fields_and_integral_confidence() {
    let mut s = sample();
    s.edges[0].line = None; s.edges[0].ref_name = None; s.edges[0].confidence = 1.0;
    assert!(format_suspects(&[s]).ends_with("    appendSensitivityAuditEntry  packages/kits/GeniusLocusKit/Sources/GeniusLocusKit/Verbs/SensitivityAuditVerbs.swift:?  -  exact-match 1"));
}
