// codechi:test zit
use super::{BotExit, BotOutcome};
use serde_json::json;

#[test]
fn an_outcome_holds_its_stdout_and_exit() {
    let outcome = BotOutcome {
        stdout: Some(json!({"tools": []})),
        exit: BotExit::Ok,
    };
    assert_eq!(outcome.stdout, Some(json!({"tools": []})));
    assert_eq!(outcome.exit, BotExit::Ok);
    assert_ne!(
        outcome,
        BotOutcome {
            stdout: None,
            exit: BotExit::Ok
        }
    );
}
