use std::collections::BTreeMap;
use crate::scorecard::EntryTally;
use crate::scorecard::render_scorecard;
use crate::scorecard::SideTotals;

fn zut_render_scorecard() {
    for (case, tessera, fork, lines) in [
        ("separate sides, ordering and percentages", SideTotals {
            by_kind: BTreeMap::from([
                (("plain".into(), "def".into()), EntryTally { expected: 3, found: 2, returned: 2, right: 1, line_differs: 1 }),
                (("dynamic".into(), "def".into()), EntryTally { expected: 1, found: 1, returned: 1, right: 1, line_differs: 1 }),
                (("dynamic".into(), "callers".into()), EntryTally { expected: 0, found: 0, returned: 1, right: 0, line_differs: 0 }),
            ]),
            bands: BTreeMap::from([(("low", true), (1, 2)), (("high", false), (2, 1))]), reasons: (1, 3), misses: vec!["ex callers/q: missing a a.rs:1".into()],
        }, SideTotals {
            by_kind: BTreeMap::from([(("plain".into(), "def".into()), EntryTally { expected: 2, found: 1, returned: 3, right: 2, line_differs: 1 })]),
            bands: BTreeMap::from([(("high", false), (4, 0))]), reasons: (2, 4), misses: vec!["fork miss".into()],
        }, vec![
            "## Correct answers at abc123",
            "| Kind | Answer | Tessera recall | Tessera precision | Tessera line differs | Fork recall | Fork precision | Fork line differs |",
            "| dynamic | def | 1/1 (100%) | 1/1 (100%) | 1 | - | - | 0 |",
            "| dynamic | callers | - | 0/1 (0%) | 0 | - | - | 0 |",
            "| plain | def | 2/3 (67%) | 1/2 (50%) | 1 | 1/2 (50%) | 2/3 (67%) | 1 |",
            "| all | def | 3/4 (75%) | 2/3 (67%) | 2 | 1/2 (50%) | 2/3 (67%) | 1 |",
            "| all | callers | - | 0/1 (0%) | 0 | - | - | 0 |\n\n| Band | Name only | Tessera right | Tessera wrong | Fork right | Fork wrong |",
            "| high | no | 2 | 1 | 4 | 0 |",
            "| low | yes | 1 | 2 | 0 | 0 |\n\nThe confidence score is a ranking of how an edge was bound, not a probability (server spec rule 51).",
            "Recall per band is not counted: a missed edge has no band.",
            "Expected completeness reasons named: Tessera 1/3, fork 2/4.\n",
        ]),
        ("empty sides", SideTotals::default(), SideTotals::default(), vec![
            "Expected completeness reasons named: Tessera 0/0, fork 0/0.\n",
        ]),
    ] {
        let got = render_scorecard("abc123", &tessera, &fork);
        let mut previous = 0;
        for line in lines {
            let offset = got[previous..].find(line).unwrap_or_else(|| panic!("{case}: missing or out-of-order {line:?} in {got}"));
            previous += offset + line.len();
        }
        // The reasons line ends the card: the misses are listed once, by render_scorecard_text.
        assert_eq!(&got[previous..], "", "{case}: text after the reasons line in {got}");
    }
}

case_table! {
    zut_render_scorecard,
}
