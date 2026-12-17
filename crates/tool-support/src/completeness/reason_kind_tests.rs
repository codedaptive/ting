// codechi:test rit
use super::*;

#[test]
fn each_kind_writes_its_rule_46_name_and_sorts_in_rule_46_order() {
    let rows = [
        (ReasonKind::Unresolved, "unresolved"),
        (ReasonKind::NameOnly, "name-only"),
        (ReasonKind::Dynamic, "dynamic"),
        (ReasonKind::NotIndexed, "not-indexed"),
        (ReasonKind::Stale, "stale"),
        (ReasonKind::CutShort, "cut-short"),
        (ReasonKind::IncompleteIndex, "incomplete-index"),
        (ReasonKind::NotRun, "not-run"),
        (ReasonKind::DataFiles, "dataFiles"),
    ];
    for (kind, name) in rows {
        assert_eq!(kind.as_str(), name, "{kind:?}");
    }
    let mut shuffled = vec![
        ReasonKind::IncompleteIndex,
        ReasonKind::DataFiles,
        ReasonKind::NotRun,
        ReasonKind::Stale,
        ReasonKind::Unresolved,
        ReasonKind::CutShort,
        ReasonKind::Dynamic,
        ReasonKind::NotIndexed,
        ReasonKind::NameOnly,
    ];
    shuffled.sort();
    let names: Vec<&str> = shuffled.iter().map(|kind| kind.as_str()).collect();
    assert_eq!(
        names,
        ["unresolved", "name-only", "dynamic", "not-indexed", "stale", "cut-short", "incomplete-index", "not-run", "dataFiles"]
    );
}
