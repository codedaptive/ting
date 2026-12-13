//! The failure shape of a botLink operation.

use super::bot_exit::BotExit;
use super::bot_outcome::BotOutcome;
use serde_json::json;

/// A failed operation exiting `exit`, its stdout `{"ok":false,"error":<error>}` as mootx01's botLink prints a
/// transport or usage failure, so the caller can still parse stdout.
pub fn bot_failure(exit: BotExit, error: &str) -> BotOutcome {
    BotOutcome {
        stdout: Some(json!({"ok": false, "error": error})),
        exit,
    }
}
