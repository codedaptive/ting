//! The session probe: a second `Tool`, registered beside the production `explore` in a test engine. It reads
//! and writes the session's opaque slot through `SessionCall` and reports what it holds, so a test can see what explore
//! recorded. It answers no explore question, and no default session lists it.
use std::any::Any;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use serde_json::{json, Value};
use ::server_core::protocol::SessionCall;
use ::server_core::protocol::Tool;
use ::server_core::protocol::ToolCall;
use ::server_core::protocol::ToolResult;
use ::tool_explore::explore::session::ExploreEmission;
use ::tool_explore::explore::session::ExploreSessionState;

/// The probe's MCP name.
pub const PROBE: &str = "explore_session_probe";

/// The slot type `SessionCall` lends, one per session.
pub type Slot = Mutex<Option<Box<dyn Any + Send + Sync>>>;

/// A value explore does not own; each drop adds one to the counter it was built with.
pub struct DropWatch(pub Arc<AtomicUsize>);

impl Drop for DropWatch {
    fn drop(&mut self) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

/// Serves `PROBE`. Its `op` argument picks what it does; every op answers the slot's status.
pub struct SlotProbe {
    pub drops: Arc<AtomicUsize>,
}

impl Tool for SlotProbe {
    fn name(&self) -> &str {
        PROBE
    }

    fn definition(&self) -> Value {
        json!({
            "name": PROBE,
            "description": "Test probe of the session slot.",
            "inputSchema": {"type": "object", "properties": {"projectPath": {"type": "string"}}}
        })
    }

    fn call(&self, _call: &ToolCall) -> Result<ToolResult, String> {
        Err("the session probe needs a session".to_string())
    }

    fn call_in_session(&self, call: &ToolCall, session: &SessionCall<'_>) -> Result<ToolResult, String> {
        let slot = session.session_state;
        let op = call.args.get("op").and_then(Value::as_str).unwrap_or_default();
        let report = match op {
            "snapshot" => status(slot, false),
            "view" => status(slot, true),
            "store_unknown" => store(slot, Box::new(7_u32)),
            "store_drop_watch" => store(slot, Box::new(DropWatch(self.drops.clone()))),
            "poison" => poison(slot),
            "seed" => seed(slot, call.args.get("emission").cloned().unwrap_or_default())?,
            other => return Err(format!("unknown probe op {other}")),
        };
        Ok(ToolResult::text(report.to_string()))
    }
}

/// What the slot holds: `empty`, `typed` (with the projects, detached), `unknown` (a u32 value is shown as itself) or
/// `poisoned`. Reading never clears poison: a poisoned lock is only reported.
fn status(slot: &Slot, view: bool) -> Value {
    let poisoned = slot.is_poisoned();
    let Ok(held) = slot.lock() else {
        return json!({"kind": "poisoned", "poisoned": poisoned});
    };
    let Some(value) = held.as_ref() else {
        return json!({"kind": "empty", "poisoned": poisoned});
    };
    if let Some(state) = value.downcast_ref::<ExploreSessionState>() {
        let projects = if view {
            json!(state.view().projects)
        } else {
            json!(state.snapshot())
        };
        return json!({"kind": "typed", "poisoned": poisoned, "projects": projects});
    }
    let number = value.downcast_ref::<u32>().copied();
    json!({"kind": "unknown", "poisoned": poisoned, "value": number})
}

fn store(slot: &Slot, value: Box<dyn Any + Send + Sync>) -> Value {
    *slot.lock().unwrap() = Some(value);
    status(slot, false)
}

/// Panics while holding the lock, which poisons the slot exactly as a panicking tool would.
fn poison(slot: &Slot) -> Value {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let _held = slot.lock().unwrap();
        panic!("deliberate poison: the probe panics while holding the slot");
    }));
    status(slot, false)
}

/// Records a synthetic `emission` into typed state, creating it in an empty slot and leaving unknown types intact.
/// This injects missing or mismatched fingerprint evidence without depending on a renderer to produce it.
fn seed(slot: &Slot, emission: Value) -> Result<Value, String> {
    let emission: ExploreEmission = serde_json::from_value(emission).map_err(|e| e.to_string())?;
    let mut held = slot.lock().map_err(|e| e.to_string())?;
    let value = held.get_or_insert_with(|| Box::new(ExploreSessionState::default()));
    if let Some(state) = value.downcast_mut::<ExploreSessionState>() {
        state.record(emission);
    }
    drop(held);
    Ok(status(slot, false))
}
