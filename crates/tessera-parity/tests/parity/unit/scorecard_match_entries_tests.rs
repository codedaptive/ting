use crate::scorecard::EntryMatch;
use crate::scorecard::EntryTally;
use crate::scorecard::LabelRow;
use crate::scorecard::match_entries;
use crate::scorecard::ReturnedEntry;

fn label(symbol: &str, file: &str, line: Option<u32>) -> LabelRow {
    LabelRow { id: "q".into(), answer: "callers".into(), symbol: symbol.into(), file: file.into(), line }
}
fn entry(symbol: &str, file: &str, line: u32) -> ReturnedEntry {
    ReturnedEntry { symbol: symbol.into(), file: file.into(), line, confidence: None, name_only: false }
}

fn zut_match_entries() {
    for (case, expected, returned, want) in [
        ("dedup, missing, wrong and line difference",
            vec![label("-", "-", None), label("a", "a.rs", Some(1)), label("a", "a.rs", Some(9)), label("b", "b.rs", None)],
            vec![entry("a", "a.rs", 2), entry("a", "a.rs", 1), entry("c", "c.rs", 3), entry("c", "c.rs", 4)],
            EntryMatch { tally: EntryTally { expected: 2, found: 1, returned: 2, right: 1, line_differs: 1 }, missed: vec![label("b", "b.rs", None)], right: vec![entry("a", "a.rs", 2)], wrong: vec![entry("c", "c.rs", 3)], line_differs: vec![(label("a", "a.rs", Some(1)), entry("a", "a.rs", 2))] }),
        ("none row", vec![label("-", "-", None)], vec![], EntryMatch::default()),
        ("no expected line", vec![label("a", "a.rs", None)], vec![entry("a", "a.rs", 7)],
            EntryMatch { tally: EntryTally { expected: 1, found: 1, returned: 1, right: 1, line_differs: 0 }, missed: vec![], right: vec![entry("a", "a.rs", 7)], wrong: vec![], line_differs: vec![] }),
        ("same line", vec![label("a", "a.rs", Some(7))], vec![entry("a", "a.rs", 7)],
            EntryMatch { tally: EntryTally { expected: 1, found: 1, returned: 1, right: 1, line_differs: 0 }, missed: vec![], right: vec![entry("a", "a.rs", 7)], wrong: vec![], line_differs: vec![] }),
    ] {
        assert_eq!(match_entries(&expected, &returned), want, "{case}");
    }
}

case_table! {
    zut_match_entries,
}
