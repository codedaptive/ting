use crate::scorecard::{confidence_band, BANDS};

fn zut_confidence_band() {
    assert_eq!(BANDS, ["high", "mid", "low", "weak", "none"]);
    for (score, want) in [(Some(1.0), "high"), (Some(0.9), "high"), (Some(0.89), "mid"), (Some(0.8), "mid"), (Some(0.79), "low"), (Some(0.5), "low"), (Some(0.49), "weak"), (None, "none")] {
        assert_eq!(confidence_band(score), want, "{score:?}");
    }
}

case_table! {
    zut_confidence_band,
}
