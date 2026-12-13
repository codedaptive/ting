//! What one botLink operation prints and exits with.

use super::bot_exit::BotExit;
use serde_json::Value;

/// The result of one botLink operation: the one JSON value for stdout (None: stdout stays empty, as for an
/// `rpc` notification) and the exit code.
#[derive(Debug, Clone, PartialEq)]
pub struct BotOutcome {
    pub stdout: Option<Value>,
    pub exit: BotExit,
}
