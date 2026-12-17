use shared_model::NodeKind;
use tool_explore_notes::*;
use tool_explore_session::ExploreLineRange;
use tool_explore_source::*;
fn span(name: &str, start: u32, end: u32, importance: f64, spine: bool) -> ExploreWantedSpan {
    ExploreWantedSpan {
        name: name.into(),
        kind: NodeKind::Method.to_string(),
        start,
        end,
        importance,
        spine,
        qualified_name: None,
    }
}
#[test]
fn completeness_uses_delivered_ranges_not_the_renderer_intentions() {
    let wanted = [
        span("inside", 10, 20, 1.0, false),
        span("straddles", 25, 60, 1.0, false),
        span("absent", 90, 95, 1.0, false),
    ];
    assert_eq!(
        elided_wanted_spans(&wanted, &[ExploreLineRange { start: 1, end: 40 }])
            .iter()
            .map(|s| s.name.as_str())
            .collect::<Vec<_>>(),
        ["straddles", "absent"]
    );
    assert!(elided_wanted_spans(
        &[span("whole", 5, 45, 1.0, false)],
        &[ExploreLineRange { start: 1, end: 30 }, ExploreLineRange { start: 31, end: 50 }]
    )
    .is_empty());
    let ordered = elided_wanted_spans(
        &[
            span("late", 80, 81, 9.0, false),
            span("peripheral", 5, 6, 1.0, false),
            span("flow", 50, 60, 3.0, true),
            span("early", 40, 41, 9.0, false),
        ],
        &[],
    );
    assert_eq!(
        ordered.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(),
        ["flow", "early", "late", "peripheral"]
    );
}
#[test]
fn gap_names_spend_only_spare_budget_and_never_replace_source() {
    let parts = [
        SourcePart { range: ExploreLineRange { start: 1, end: 5 }, text: "ONE".into() },
        SourcePart { range: ExploreLineRange { start: 40, end: 45 }, text: "TWO".into() },
        SourcePart { range: ExploreLineRange { start: 80, end: 85 }, text: "THREE".into() },
    ];
    let nodes = [
        ElidedSymbolRef { name: "first".into(), kind: NodeKind::Function.to_string(), start_line: 20 },
        ElidedSymbolRef { name: "second".into(), kind: NodeKind::Function.to_string(), start_line: 60 },
    ];
    let bare = "ONE\n\n... (gap) ...\n\nTWO\n\n... (gap) ...\n\nTHREE";
    assert_eq!(join_parts_with_named_gaps("f.ts", &parts, &nodes, Some(0)), bare);
    let one = join_parts_with_named_gaps("f.ts", &parts, &nodes, Some("first (f.ts:20)".len() + 8));
    assert!(one.contains("first (f.ts:20)"));
    assert!(!one.contains("second (f.ts:60)"));
    assert!(join_parts_with_named_gaps("f.ts", &parts, &nodes, None).contains("second (f.ts:60)"));
}
#[test]
fn trimmed_notes_never_claim_complete_and_name_qualified_followups() {
    let mut method = span("as_sql", 776, 1003, 9.0, true);
    method.qualified_name = Some("SQLCompiler::as_sql".into());
    let trimmed = [ExplorePartialFile { file_path: "src/common/compiler.py".into(), elided: vec![method] }];
    let notes =
        explore_completeness_notes(1, &trimmed, &["src/common/compiler.py".into(), "src/node/compiler.py".into()]);
    assert!(notes[0].contains("`common/compiler.py`"));
    assert!(notes[0].contains("`SQLCompiler.as_sql`"));
    for n in notes {
        assert!(!n.contains("Complete source"));
        assert!(n.contains("treat it as already Read"));
        assert!(!n.contains("use Read"));
    }
    assert!(explore_completeness_notes(0, &trimmed, &[])[0].contains("Verbatim source for these files"));
    assert!(explore_completeness_notes(4, &[], &[])[0].contains("Complete source for 4 files"));
}

#[path = "source_helpers_epilogue.rs"]
mod epilogue;
