// codechi:test zut
use super::*;

#[test]
fn zut_each_kind_gives_its_words_or_none_when_it_does_not_apply() {
    let seven = ["a", "b", "c", "d", "e", "f", "g"];
    let rows: [(ReasonKind, usize, &[&str], Option<&str>); 29] = [
        (ReasonKind::Unresolved, 1, &["parse"], Some("1 unresolved reference named parse")),
        (ReasonKind::Unresolved, 3, &["parse", "run"], Some("3 unresolved references named parse, run")),
        (ReasonKind::Unresolved, 9, &seven, Some("9 unresolved references named a, b, c, d, e, +2 more")),
        (ReasonKind::Unresolved, 0, &["parse"], None),
        (ReasonKind::Unresolved, 2, &[], None),
        (ReasonKind::NameOnly, 1, &["x"], Some("1 edge bound by name only")),
        (ReasonKind::NameOnly, 4, &[], Some("4 edges bound by name only")),
        (ReasonKind::NameOnly, 0, &[], None),
        (ReasonKind::Dynamic, 0, &["run"], Some("dynamic dispatch can reach run")),
        (ReasonKind::Dynamic, 1, &["a", "b", "c", "d", "e"], Some("dynamic dispatch can reach a, b, c, d, e")),
        (ReasonKind::Dynamic, 2, &["a", "b", "c", "d", "e", "f"], Some("dynamic dispatch can reach a, b, c, d, e, +1 more")),
        (ReasonKind::Dynamic, 3, &[], None),
        (ReasonKind::NotIndexed, 1, &[], Some("1 file not in the index")),
        (ReasonKind::NotIndexed, 2, &["ignored"], Some("2 files not in the index")),
        (ReasonKind::NotIndexed, 0, &[], None),
        (ReasonKind::Stale, 1, &["a.rs"], Some("1 file differs on disk from the index: a.rs")),
        (ReasonKind::Stale, 2, &["a.rs", "b.rs"], Some("2 files differ on disk from the index: a.rs, b.rs")),
        (ReasonKind::Stale, 0, &["a.rs"], None),
        (ReasonKind::CutShort, 0, &["the limit of 20"], Some("cut short by the limit of 20")),
        (ReasonKind::CutShort, 5, &["depth 2", "other"], Some("cut short by depth 2")),
        (ReasonKind::CutShort, 1, &[], None),
        (ReasonKind::IncompleteIndex, 1, &[], Some("the index's last build or sync did not finish, and a sync is finishing it")),
        (ReasonKind::IncompleteIndex, 2, &["x"], Some("the index's last build or sync did not finish in x, and a sync is finishing it")),
        (ReasonKind::IncompleteIndex, 2, &seven, Some("the index's last build or sync did not finish in a, b, c, d, e, +2 more, and a sync is finishing it")),
        (ReasonKind::IncompleteIndex, 0, &["x"], None),
        (ReasonKind::IncompleteIndex, 0, &[], None),
        (ReasonKind::NotRun, 0, &["search cannot run: x"], Some("query not run: search cannot run: x")),
        (ReasonKind::NotRun, 3, &["why", "other"], Some("query not run: why")),
        (ReasonKind::NotRun, 1, &[], None),
    ];
    for (kind, count, names, expected) in rows {
        let got = reason_details(kind, count, names);
        let want = expected.map(|detail| CompletenessReason { kind, detail: detail.to_string() });
        assert_eq!(got, want, "{kind:?} count {count} names {names:?}");
    }
}
