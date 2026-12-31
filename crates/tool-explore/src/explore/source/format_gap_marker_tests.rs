// codechi:test rit
use super::*;
use ::shared::NodeKind;
#[test]
fn gaps_name_capped_followups_or_stay_bare() {
    assert_eq!(format_gap_marker("a", &[]), "\n\n... (gap) ...\n\n");
    let e = (1..=8)
        .map(|i| ElidedSymbolRef {
            name: format!("f{i}"),
            kind: NodeKind::Function.to_string(),
            start_line: i,
        })
        .collect::<Vec<_>>();
    let s = format_gap_marker("a.rs", &e);
    assert!(s.contains("f1 (a.rs:1)"));
    assert!(s.contains("+2 more"));
    assert!(!s.contains("f7 ("));
}
