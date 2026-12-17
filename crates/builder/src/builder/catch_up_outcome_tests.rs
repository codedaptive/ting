// codechi:test zut
use super::CatchUpOutcome;

#[test]
fn each_outcome_is_written_by_its_kind_and_read_back() {
    let rows = [(CatchUpOutcome::CaughtUp, r#"{"kind":"caughtUp"}"#), (CatchUpOutcome::TimedOut, r#"{"kind":"timedOut"}"#)];
    for (outcome, wire) in rows {
        assert_eq!(serde_json::to_string(&outcome).unwrap(), wire, "{outcome:?}");
        assert_eq!(serde_json::from_str::<CatchUpOutcome>(wire).unwrap(), outcome, "{wire}");
    }
}
