// codechi:test zit
use crate::cli_server::Server;
use crate::own_layer_published::layered;
use crate::process_slot::process_slot;
use ::shared::test_repo::TempDir;
use serde_json::Value;

#[test]
fn zit_status_reports_the_published_own_layer_store_format() {
    let _slot = process_slot(false);
    let stack = TempDir::new("status-layered-store-format");
    let state = TempDir::new("status-layered-store-format-state");
    layered(&stack.path, Some(&state.path));
    let server = Server::new(state.path.clone());
    let version = ::store::schema::STORE_SCHEMA_VERSION;
    let expected = format!("Format:  {version}");
    let mut failures = Vec::new();

    for (format, args) in [("text", &["status"][..]), ("json", &["status", "-j"][..])] {
        let output = server.command(&stack.path)
            .env_remove("CCTING_DIR")
            .env_remove("CCTING_STATUS_DEADLINE_MS")
            .env("CCTING_NO_WATCH", "1")
            .args(args)
            .output().unwrap();
        assert!(output.status.success(), "{format}: {}", String::from_utf8_lossy(&output.stderr));
        let answer = String::from_utf8(output.stdout).unwrap();
        match format {
            "text" if !answer.lines().any(|line| line == expected) => {
                failures.push(format!("text missing {expected}: {answer}"));
            }
            "json" => {
                let value: Value = serde_json::from_str(&answer).unwrap();
                for key in ["storeFormat", "currentStoreFormat"] {
                    if value["index"][key] != version {
                        failures.push(format!("json index.{key}: expected {version}: {answer}"));
                    }
                }
            }
            _ => {}
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
