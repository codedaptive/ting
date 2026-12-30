// codechi:test zit

use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use serde_json::{json, Value};
use server_core::anchor::resolve_repo_anchor;
use server_core::projects::{open_fake_project, OpenProjects};
use server_core::protocol::{LayerState, QueuePlace, SessionCall, Tool, ToolCall, ToolRegistry, ToolResult};
use server_host::builder::{ProjectBuilder, ProjectEnsureOutcome};
use server_host::engine::Engine;
use server_host::protocol::Session;

use super::fixture::{init_repo, TempDir};
use super::Client;

struct Builder {
    gate: (Mutex<bool>, Condvar),
    ensures: AtomicUsize,
}

impl Builder {
    fn wait(&self) {
        let (lock, ready) = &self.gate;
        drop(ready.wait_while(lock.lock().unwrap(), |open| !*open).unwrap());
    }

    fn open(&self) {
        let (lock, ready) = &self.gate;
        *lock.lock().unwrap() = true;
        ready.notify_all();
    }
}

impl ProjectBuilder for Builder {
    fn layer_state_in(&self, _: &Path, _: Option<&str>, _: bool) -> Option<LayerState> {
        self.wait();
        None
    }

    fn queue_place_in(&self, _: &Path, _: Option<&str>, _: bool) -> Option<QueuePlace> {
        self.wait();
        None
    }

    fn layer_state_by(&self, _: &Path, _: Option<&str>, _: Instant) -> Option<LayerState> {
        self.wait();
        None
    }

    fn queue_place_by(&self, _: &Path, _: Option<&str>, _: Instant) -> Option<QueuePlace> {
        self.wait();
        None
    }

    fn ensure(&self, _: &Path, _: &Path) -> ProjectEnsureOutcome {
        self.ensures.fetch_add(1, Ordering::SeqCst);
        self.wait();
        ProjectEnsureOutcome::default()
    }

    fn ensure_in(&self, path: &Path, root: &Path, _: Option<&str>) -> ProjectEnsureOutcome {
        self.ensure(path, root)
    }

    fn release(&self, _: &Path) {}
    fn stop(&self) {}
}

struct Probe(&'static str);

impl Tool for Probe {
    fn name(&self) -> &str { self.0 }
    fn definition(&self) -> Value { json!({"name": self.0, "inputSchema": {"type": "object"}}) }
    fn call(&self, _: &ToolCall) -> Result<ToolResult, String> {
        Err("session context was not dispatched".into())
    }
    fn call_in_session(&self, _: &ToolCall, session: &SessionCall<'_>) -> Result<ToolResult, String> {
        let reads = session.status_reads.map(|reads| json!({
            "notReadInTime": reads.not_read_in_time,
            "layerStateIsNone": reads.layer_state.is_none(),
        }));
        Ok(ToolResult::text(json!({"statusReads": reads}).to_string()))
    }
}

struct StatusProbe;

impl Tool for StatusProbe {
    fn name(&self) -> &str { "status" }
    fn definition(&self) -> Value { Probe("status").definition() }
    fn answers_without_builder(&self) -> bool { true }
    fn call(&self, call: &ToolCall) -> Result<ToolResult, String> { Probe("status").call(call) }
    fn call_in_session(&self, call: &ToolCall, session: &SessionCall<'_>) -> Result<ToolResult, String> {
        Probe("status").call_in_session(call, session)
    }
}

#[test]
fn zit_mcp_status_reads_obey_the_builder_deadline() {
    for (name, stall, expected_ensures) in [("status", true, 0), ("explore", false, 1)] {
        let temp = TempDir::new(name);
        let repo = init_repo(&temp.path.join("repo"));
        if !stall {
            let store = store::Store::open_writer(&store::location::database_path(&repo)).unwrap();
            store.finish_index_job(&Default::default(), &[], 1).unwrap();
            store.close().unwrap();
        }
        let builder = Arc::new(Builder { gate: (Mutex::new(!stall), Condvar::new()), ensures: AtomicUsize::new(0) });
        let mut registry = ToolRegistry::new();
        registry.register(Box::new(StatusProbe));
        registry.register(Box::new(Probe("explore")));
        let engine = Engine::new(registry, OpenProjects::new(open_fake_project(), None)).with_builder(builder.clone());
        let session = Session::shared(Some(resolve_repo_anchor(&repo)), &[], Arc::new(engine));
        let (sent, received) = mpsc::channel();
        let worker = std::thread::spawn(move || {
            let mut client = Client::start(session);
            let reply = client.request(1, "tools/call", json!({"name": name, "arguments": {"projectPath": repo}}));
            let _ = sent.send(reply);
            client.close();
        });
        let reply = received.recv_timeout(Duration::from_secs(30));
        builder.open();
        let reply = reply.unwrap_or_else(|error| panic!("status waited on the builder: {error}"));
        worker.join().unwrap();
        assert!(reply.get("error").is_none(), "{name}: {reply}");
        assert_eq!(reply["result"]["isError"], Value::Null, "{name}: {reply}");
        let value: Value = serde_json::from_str(reply["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
        if stall {
            assert_eq!(value["statusReads"], json!({"notReadInTime": ["layerBuild", "indexSync"], "layerStateIsNone": true}));
        } else {
            assert_eq!(value["statusReads"], Value::Null);
        }
        assert_eq!(builder.ensures.load(Ordering::SeqCst), expected_ensures, "{name}");
    }
}
