// codechi:test zit
use super::{bot_failure, BotExit};
use serde_json::json;

#[test]
fn a_failure_prints_ok_false_and_the_error() {
    let outcome = bot_failure(BotExit::Usage, "bad");
    assert_eq!(outcome.stdout, Some(json!({"ok": false, "error": "bad"})));
    assert_eq!(outcome.exit, BotExit::Usage);
}
