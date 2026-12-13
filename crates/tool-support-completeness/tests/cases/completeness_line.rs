use tool_support_completeness::*;

fn reason(kind: ReasonKind, detail: &str) -> CompletenessReason {
    CompletenessReason { kind, detail: detail.to_string() }
}

#[test]
fn the_line_says_complete_or_lists_reasons_in_rule_46_order() {
    let rows = [
        (vec![], "Complete."),
        (
            vec![reason(ReasonKind::NotIndexed, "1 file not in the index")],
            "May be missing edges: 1 file not in the index",
        ),
        (
            vec![
                reason(ReasonKind::NotIndexed, "1 file not in the index"),
                reason(ReasonKind::Unresolved, "3 unresolved references named parse"),
            ],
            "May be missing edges: 3 unresolved references named parse; 1 file not in the index",
        ),
        (
            vec![
                reason(ReasonKind::CutShort, "cut short by depth 2"),
                reason(ReasonKind::Dynamic, "dynamic dispatch can reach b"),
                reason(ReasonKind::NameOnly, "2 edges bound by name only"),
                reason(ReasonKind::Dynamic, "dynamic dispatch can reach a"),
            ],
            "May be missing edges: 2 edges bound by name only; dynamic dispatch can reach b; \
             dynamic dispatch can reach a; cut short by depth 2",
        ),
        (vec![reason(ReasonKind::DataFiles, "4")], "Complete."),
        (
            vec![reason(ReasonKind::DataFiles, "4"), reason(ReasonKind::NotIndexed, "1 file not in the index")],
            "May be missing edges: 1 file not in the index",
        ),
    ];
    for (reasons, expected) in rows {
        assert_eq!(completeness_line(&Completeness { reasons }), expected);
    }
}
