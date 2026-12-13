use super::*;

#[test]
fn epilogue_reserves_pointer_entries_before_optional_trimmed_note_detail() {
    let entries = (0..5).map(|i| format!("- src/{i}/{}.ts: handler:10", "x".repeat(40))).collect::<Vec<_>>();
    let note = |n: usize| vec![String::new(), "---".into(), format!("> {}", "x".repeat(n))];
    let notes = vec![note(470), note(390), note(330)];
    let opts = EpilogueOptions {
        room: room_for_lines(&notes[2]) + 20,
        note_candidates: notes.clone(),
        note_yields: true,
        pointer_entries: entries.clone(),
        pointer_omitted: 20,
    };
    let fitted = fit_explore_epilogue(&opts);
    assert!(fitted.note.is_empty());
    assert!(fitted.pointers.iter().any(|s| s.starts_with("- src/")));
    assert!(fitted.room >= 0);
    let complete = fit_explore_epilogue(&EpilogueOptions { note_yields: false, ..opts });
    assert_eq!(complete.note, notes[2]);
    assert!(complete.pointers.is_empty());
}
#[test]
fn rendered_range_reports_only_real_lines_and_preserves_disk_bytes() {
    let text = "  first\r\n\tsecond😀\r\n";
    let part = render_source_range(text, ExploreLineRange { start: 2, end: 20 }, true).unwrap();
    assert_eq!(part.range, ExploreLineRange { start: 2, end: 3 });
    assert_eq!(part.text, "2\t\tsecond😀\r\n3\t");
    assert!(render_source_range(text, ExploreLineRange { start: 99, end: 100 }, true).is_none());
    assert!(render_source_range(text, ExploreLineRange { start: 0, end: 1 }, true).is_none());
}
