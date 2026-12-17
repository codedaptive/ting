// codechi:test zit
use super::*;

#[test]
fn add_keeps_a_reason_in_order_and_ignores_none() {
    let first = CompletenessReason { kind: ReasonKind::Stale, detail: "1 file differs on disk from the index: a.rs".to_string() };
    let second = CompletenessReason { kind: ReasonKind::Unresolved, detail: "1 unresolved reference named run".to_string() };
    let mut completeness = Completeness::default();
    completeness.add(None);
    assert_eq!(completeness.reasons, []);
    completeness.add(Some(first.clone()));
    completeness.add(None);
    completeness.add(Some(second.clone()));
    assert_eq!(completeness.reasons, [first, second]);
}
