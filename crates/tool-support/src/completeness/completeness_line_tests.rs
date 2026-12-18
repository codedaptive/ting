// codechi:test zit
use super::*;

fn reason(kind: ReasonKind, detail: &str) -> CompletenessReason {
    CompletenessReason { kind, detail: detail.to_string() }
}

#[test]
fn the_line_says_complete_or_lists_reasons_in_rule_46_order() {
    let rows = [
        (vec![], 0, "Complete."),
        (
            vec![reason(ReasonKind::NotIndexed, "1 file not in the index")],
            0,
            "May be missing edges: 1 file not in the index",
        ),
        (
            vec![
                reason(ReasonKind::NotIndexed, "1 file not in the index"),
                reason(ReasonKind::Unresolved, "3 unresolved references named parse"),
            ],
            0,
            "May be missing edges: 3 unresolved references named parse; 1 file not in the index",
        ),
        (
            vec![
                reason(ReasonKind::CutShort, "cut short by depth 2"),
                reason(ReasonKind::Dynamic, "dynamic dispatch can reach b"),
                reason(ReasonKind::NameOnly, "2 edges bound by name only"),
                reason(ReasonKind::Dynamic, "dynamic dispatch can reach a"),
            ],
            0,
            "May be missing edges: 2 edges bound by name only; dynamic dispatch can reach b; \
             dynamic dispatch can reach a; cut short by depth 2",
        ),
        (vec![], 4, "Complete."),
        (
            vec![reason(ReasonKind::NotIndexed, "1 file not in the index")],
            4,
            "May be missing edges: 1 file not in the index",
        ),
    ];
    for (reasons, data_files, expected) in rows {
        assert_eq!(completeness_line(&Completeness { reasons, data_files }), expected);
    }
}
