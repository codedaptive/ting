use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use tool_protocol::{SessionCall, Tool, ToolCall, ToolResult};

struct StoredState {
    calls: usize,
    drops: Arc<AtomicUsize>,
}

impl Drop for StoredState {
    fn drop(&mut self) {
        self.drops.fetch_add(1, Ordering::SeqCst);
    }
}

/// Observe the trusted root, state lifetime and savings on each dispatch.
#[derive(Default)]
pub struct SessionProbe {
    pub calls: Arc<AtomicUsize>,
    pub drops: Arc<AtomicUsize>,
}

impl Tool for SessionProbe {
    fn name(&self) -> &str {
        "explore"
    }

    fn definition(&self) -> Value {
        json!({"name": self.name(), "inputSchema": {"type": "object"}})
    }

    fn call(&self, _: &ToolCall) -> Result<ToolResult, String> {
        Err("the session context was not dispatched".into())
    }

    fn call_in_session(&self, call: &ToolCall, session: &SessionCall<'_>) -> Result<ToolResult, String> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let mut slot = session.session_state.lock().unwrap();
        let stored = slot.get_or_insert_with(|| Box::new(StoredState { calls: 0, drops: self.drops.clone() }));
        let state = stored.downcast_mut::<StoredState>().unwrap();
        state.calls += 1;
        let credit = session.savings.map(|account| {
            (account.line_on(), account.credit(&[("file".into(), "version".into())]).len())
        });
        Ok(ToolResult::text(json!({
            "anchorRoot":call.anchor.root, "projectPath":call.project_path, "cliIndexRoot":session.cli_index_root,
            "calls": state.calls, "has_builder": session.has_builder, "credit": credit
        }).to_string()))
    }
}

/// Observe the order of calls and project opens.
pub struct ProbeTool {
    pub calls: Arc<AtomicUsize>,
    pub open_root: Option<PathBuf>,
    pub before_open: Box<dyn Fn() + Send + Sync>,
    pub text: &'static str,
}

impl Tool for ProbeTool {
    fn name(&self) -> &str {
        "explore"
    }

    fn definition(&self) -> Value {
        json!({"name": self.name(), "inputSchema": {"type": "object"}})
    }

    fn call(&self, call: &ToolCall) -> Result<ToolResult, String> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        (self.before_open)();
        if let Some(root) = &self.open_root {
            drop(call.projects.open(root)?);
        }
        Ok(ToolResult::text(self.text))
    }
}
