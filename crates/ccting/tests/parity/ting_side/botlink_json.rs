//! Checks that `call` is exactly `botlink call <tool> <json>` and returns the parsed JSON, so callers compare
//! arguments as JSON values, not as text.
use serde_json::Value;

use super::fake_call::FakeCall;

pub fn botlink_json(call: &FakeCall, tool: &str) -> Value {
    assert_eq!(
        call.args.len(),
        4,
        "the fake expected `botlink call {tool} <json>`, saw {:?}",
        call.args
    );
    assert_eq!(call.args[..3], ["botlink", "call", tool], "argv {:?}", call.args);
    serde_json::from_str(&call.args[3])
        .unwrap_or_else(|e| panic!("botlink's arguments are not JSON ({e}): {}", call.args[3]))
}
