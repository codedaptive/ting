use std::collections::BTreeMap;
use crate::scorecard::EntryTally;
use crate::scorecard::ExampleScore;
use crate::scorecard::SideTotals;
use crate::scorecard::sum_scores;

fn zut_sum_scores() {
    for (case, scores, want) in [
        ("add within kind, retain other kind", vec![
            ExampleScore { kind: "plain".into(), answers: BTreeMap::from([("def".into(), EntryTally { expected: 2, found: 1, returned: 3, right: 1, line_differs: 1 })]), bands: BTreeMap::from([(("high", false), (1, 2))]), reasons: (1, 2), misses: vec!["first".into()], ..ExampleScore::default() },
            ExampleScore { kind: "plain".into(), answers: BTreeMap::from([("def".into(), EntryTally { expected: 1, found: 1, returned: 1, right: 1, line_differs: 1 })]), bands: BTreeMap::from([(("high", false), (2, 1))]), reasons: (2, 3), misses: vec!["second".into()], ..ExampleScore::default() },
            ExampleScore { kind: "dynamic".into(), answers: BTreeMap::from([("def".into(), EntryTally { expected: 1, found: 0, returned: 0, right: 0, line_differs: 0 })]), ..ExampleScore::default() },
        ], SideTotals { by_kind: BTreeMap::from([(("plain".into(), "def".into()), EntryTally { expected: 3, found: 2, returned: 4, right: 2, line_differs: 2 }), (("dynamic".into(), "def".into()), EntryTally { expected: 1, found: 0, returned: 0, right: 0, line_differs: 0 })]), bands: BTreeMap::from([(("high", false), (3, 3))]), reasons: (3, 5), misses: vec!["first".into(), "second".into()] }),
        ("empty", vec![], SideTotals::default()),
    ] {
        assert_eq!(sum_scores(&scores), want, "{case}");
    }
}

case_table! {
    zut_sum_scores,
}
