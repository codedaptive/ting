// codechi:test rit
use super::phase_line;
use ::index::{IndexPhase, IndexProgress};

#[test]
fn zut_phase_changes_ignore_batch_stores_and_repeated_reports() {
    let mut last = None;
    let mut out = Vec::new();
    for phase in [IndexPhase::Scanning, IndexPhase::Scanning, IndexPhase::Scanning,
        IndexPhase::Parsing, IndexPhase::Storing, IndexPhase::Parsing, IndexPhase::Storing,
        IndexPhase::Resolving, IndexPhase::Resolving, IndexPhase::Linking, IndexPhase::Linking] {
        let p = IndexProgress { phase, current: 1, total: 2, current_file: None };
        phase_line(&mut last, &p, &mut out).unwrap();
    }
    assert_eq!(out, b"Scanning files...\nParsing code...\nResolving refs...\nLinking dynamic dispatch...\n");
    assert_eq!(last, Some(IndexPhase::Linking));
}

#[test]
fn zut_initial_storing_report_is_silent_and_does_not_change_last_phase() {
    let mut last = None;
    let mut out = Vec::new();
    let p = IndexProgress { phase: IndexPhase::Storing, current: 1, total: 2, current_file: None };
    phase_line(&mut last, &p, &mut out).unwrap();
    assert!(out.is_empty());
    assert_eq!(last, None);
}
