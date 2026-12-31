// codechi:test zut
use super::{WorkerBuilt, WorkerOutcome};
use ::index::new_index_result;

pub(super) fn failed() -> WorkerOutcome {
    WorkerOutcome::Failed { message: "busy".into(), warnings: vec!["retry".into()] }
}

#[test]
fn outcome_lines() {
    let result = WorkerBuilt::from(&new_index_result(3, 0.0));
    let rows = [
        (WorkerOutcome::Built { result }, concat!(
            r#"{"type":"built","result":{"answer":{"success":false,"cancelled":false,"filesDiscovered":3,"#,
            r#""filesIndexed":0,"filesUnsupported":0,"filesSkipped":0,"filesErrored":0,"nodesCreated":0,"#,
            r#""edgesCreated":0,"referencesStored":0,"errors":[],"resolutionError":null,"totalMs":0.0,"#,
            r#""warnings":[]},"notRunReason":""}}"#,
        )),
        (failed(), r#"{"type":"failed","message":"busy","warnings":["retry"]}"#),
    ];
    for (outcome, line) in rows {
        assert_eq!(serde_json::to_string(&outcome).unwrap(), line);
        assert_eq!(serde_json::from_str::<WorkerOutcome>(line).unwrap(), outcome);
    }
    assert!(serde_json::from_str::<WorkerOutcome>(r#"{"type":"unknown"}"#).is_err());
}
