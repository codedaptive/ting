use std::collections::BTreeMap;
use crate::scorecard::band_tally;
use crate::scorecard::ReturnedEntry;

fn entry(confidence: Option<f64>, name_only: bool) -> ReturnedEntry {
    ReturnedEntry { symbol: "a".into(), file: "a.rs".into(), line: 1, confidence, name_only }
}

fn zut_band_tally() {
    for (case, right, wrong, want) in [
        ("mixed", vec![entry(Some(0.9), false), entry(Some(0.95), false), entry(None, true)],
            vec![entry(Some(0.9), false), entry(Some(0.7), true), entry(None, true)],
            BTreeMap::from([(("high", false), (2, 1)), (("low", true), (0, 1)), (("none", true), (1, 1))])),
        ("empty", vec![], vec![], BTreeMap::new()),
    ] {
        assert_eq!(band_tally(&right, &wrong), want, "{case}");
    }
}

case_table! {
    zut_band_tally,
}
