use serde_json::{json, Value};
use server_core::protocol::{Tool, ToolCall, ToolResult};
use std::sync::{Condvar, Mutex};
use std::time::Duration;

pub struct BarrierTool {
    arrived: Mutex<usize>,
    changed: Condvar,
}

impl BarrierTool {
    pub fn new() -> Self {
        Self { arrived: Mutex::new(0), changed: Condvar::new() }
    }
}

impl Tool for BarrierTool {
    fn name(&self) -> &str { "probe" }

    fn definition(&self) -> Value {
        json!({"name":"probe", "description":"Rendezvous", "inputSchema":{"type":"object", "properties":{"projectPath":{"type":"string"}}}})
    }

    fn call(&self, _: &ToolCall) -> Result<ToolResult, String> {
        let mut arrived = self.arrived.lock().unwrap();
        *arrived += 1;
        self.changed.notify_all();
        let (arrived, _) = self.changed.wait_timeout_while(arrived, Duration::from_secs(30), |n| *n < 2).unwrap();
        Ok(ToolResult::text(if *arrived >= 2 { "met" } else { "alone" }.to_string()))
    }
}
