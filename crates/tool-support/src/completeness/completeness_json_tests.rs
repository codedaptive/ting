// codechi:test zit
use super::*;

fn reason(kind: ReasonKind, detail: &str) -> CompletenessReason {
    CompletenessReason { kind, detail: detail.to_string() }
}

#[test]
fn the_object_says_complete_and_lists_reasons_in_rule_46_order() {
    let rows = [
        (vec![], 0, r#"{"complete":true,"reasons":[]}"#),
        (
            vec![
                reason(ReasonKind::CutShort, "cut short by the limit of 20"),
                reason(ReasonKind::Unresolved, "1 unresolved reference named run"),
            ],
            0,
            r#"{"complete":false,"reasons":[{"kind":"unresolved","detail":"1 unresolved reference named run"},{"kind":"cut-short","detail":"cut short by the limit of 20"}]}"#,
        ),
        (vec![], 4, r#"{"complete":true,"reasons":[],"dataFiles":4}"#),
        (
            vec![reason(ReasonKind::NotIndexed, "1 file not in the index")],
            4,
            r#"{"complete":false,"reasons":[{"kind":"not-indexed","detail":"1 file not in the index"}],"dataFiles":4}"#,
        ),
    ];
    for (reasons, data_files, expected) in rows {
        let json = completeness_json(&Completeness { reasons, data_files });
        assert_eq!(serde_json::to_string(&json).unwrap(), expected);
    }
}
