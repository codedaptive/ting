// codechi:test rit
use super::Session;
use crate::builder::{ProjectBuilder, ProjectEnsureOutcome};
use crate::engine::Engine;
use ::server_core::projects::{open_fake_project, OpenProjects};
use ::server_core::protocol::ToolRegistry;
use serde_json::{json, Value};
use std::path::Path;
use std::sync::Arc;

struct FakeBuilder;

impl ProjectBuilder for FakeBuilder {
    fn ensure(&self, _: &Path, _: &Path) -> ProjectEnsureOutcome {
        panic!("unexpected builder request")
    }

    fn release(&self, _: &Path) {}
    fn stop(&self) {}
}

mod integration {
    use super::*;

    #[test]
    fn zit_project_register_only_answers_the_control_client_and_ignores_params() {
        let good = json!({"root": "/r", "base": "/b", "kind": "overlay"});
        let answer = json!({"message": "Registration is no longer needed, because a folder's chain comes from version control."});
        let refusal = json!({"code": -32600, "message": "ccting/projectRegister is only for the ccting CLI"});
        for (case, control, builder, params, result, error) in [
            ("not the control client", false, false, Some(good.clone()), Value::Null, refusal),
            ("control client, good params", true, false, Some(good.clone()), answer.clone(), Value::Null),
            ("control client, with builder", true, true, Some(good), answer.clone(), Value::Null),
            ("control client, no params", true, false, None, answer.clone(), Value::Null),
            ("control client, bad kind", true, false, Some(json!({"root": "/r", "base": "/b", "kind": "layer"})), answer, Value::Null),
        ] {
            let mut engine = Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None));
            if builder {
                engine = engine.with_builder(Arc::new(FakeBuilder));
            }
            let session = Session::shared(None, &[], Arc::new(engine)).with_control_client(control);
            let mut request = json!({"jsonrpc": "2.0", "id": 3, "method": "ccting/projectRegister"});
            if let Some(params) = params {
                request["params"] = params;
            }
            let reply: Value = serde_json::from_str(&session.handle_line(&request.to_string()).unwrap()).unwrap();
            assert_eq!(reply["error"], error, "{case}");
            assert_eq!(reply["result"], result, "{case}");
        }
    }
}
