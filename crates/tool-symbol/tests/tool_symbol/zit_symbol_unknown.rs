// codechi:test zit
use ::repo_state::Vcs;
use ::tool_support::project::IndexedProject;
use ::tool_symbol::handlers::xiu_symbol::{answer_symbol, answer_symbols_in};
use serde_json::{json, Value};

use crate::indexed_repo::IndexedRepo;
use crate::xiu_session::MissedFreshSync;

#[test]
fn zit_symbol_id_in_an_unrecorded_unknown_file_is_not_read() {
    let repo = IndexedRepo::new("symbol-unknown", &[("src/a.rs", "fn alpha() {}\n")]);
    let output = std::process::Command::new("git")
        .current_dir(repo.root())
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .args(["init", "-q"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    std::fs::write(repo.root().join("src/b.rs"), "fn beta() {}\n").unwrap();
    let project = IndexedProject::open(repo.root()).unwrap();
    std::fs::write(repo.root().join(".git/config"), "[broken\n").unwrap();
    let result = ::shared::git::default_vcs().working_copy_root(repo.root());
    assert!(matches!(result, Err(::repo_state::VcsError::Failed(_)) | Err(::repo_state::VcsError::Unavailable)), "{result:?}");
    let sync = MissedFreshSync::new(Ok(0));
    let args = json!({"symbol": "src/b.rs::beta"});
    let response = answer_symbol(&project, args.as_object().unwrap(), Some(&sync));
    assert!(!response.is_error, "{:?}", response.content);
    let answer: Value = serde_json::from_str(&response.content[0].text).unwrap();
    assert_eq!(answer.get("hash"), Some(&Value::Null), "{answer}");
    assert_eq!(answer["not_indexed"], "not read: version control did not answer whether the sparse folder holds this path", "{answer}");
    assert_eq!(answer.get("source"), None, "{answer}");
    assert_ne!(answer.get("stale"), Some(&Value::Bool(true)), "{answer}");
    assert!(sync.roots.lock().unwrap().is_empty());
}

fn broken_recorded_repo(name: &str) -> IndexedRepo {
    let repo = IndexedRepo::new(name, &[("src/a.rs", "fn alpha() {}\n")]);
    let output = std::process::Command::new("git")
        .current_dir(repo.root())
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .args(["init", "-q"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    std::fs::write(repo.root().join("src/a.rs"), "fn alpha() { changed(); }\n").unwrap();
    repo
}

fn assert_no_disk_symbol_data(value: &Value) {
    match value {
        Value::Object(fields) => {
            assert!(!fields.contains_key("source"), "{value}");
            assert_ne!(fields.get("hash"), Some(&json!("29eca62946fc350392e10f18679618efd5dd118876912a46b5cc689fdd673ded")), "{value}");
            for child in fields.values() {
                assert_no_disk_symbol_data(child);
            }
        }
        Value::Array(items) => {
            for child in items {
                assert_no_disk_symbol_data(child);
            }
        }
        _ => {}
    }
}

#[test]
fn zit_symbol_bare_name_in_a_recorded_unknown_file_is_not_read() {
    let repo = broken_recorded_repo("symbol-name-unknown");
    let project = IndexedProject::open(repo.root()).unwrap();
    std::fs::write(repo.root().join(".git/config"), "[broken\n").unwrap();
    let result = ::shared::git::default_vcs().working_copy_root(repo.root());
    assert!(matches!(result, Err(::repo_state::VcsError::Failed(_)) | Err(::repo_state::VcsError::Unavailable)), "{result:?}");
    let sync = MissedFreshSync::new(Ok(0));
    let args = json!({"symbol": "alpha"});
    let response = answer_symbol(&project, args.as_object().unwrap(), Some(&sync));
    assert!(!response.is_error, "{:?}", response.content);
    let answer: Value = serde_json::from_str(&response.content[0].text).unwrap();
    assert_no_disk_symbol_data(&answer);
    assert!(sync.roots.lock().unwrap().is_empty());
}

#[test]
fn zit_symbols_in_a_recorded_unknown_file_is_not_read() {
    let repo = broken_recorded_repo("symbols-in-unknown");
    let project = IndexedProject::open(repo.root()).unwrap();
    std::fs::write(repo.root().join(".git/config"), "[broken\n").unwrap();
    let result = ::shared::git::default_vcs().working_copy_root(repo.root());
    assert!(matches!(result, Err(::repo_state::VcsError::Failed(_)) | Err(::repo_state::VcsError::Unavailable)), "{result:?}");
    let sync = MissedFreshSync::new(Ok(0));
    let args = json!({"file": "src/a.rs"});
    let response = answer_symbols_in(&project, args.as_object().unwrap(), Some(&sync));
    assert!(!response.is_error, "{:?}", response.content);
    let answer: Value = serde_json::from_str(&response.content[0].text).unwrap();
    assert_eq!(answer.get("hash"), Some(&Value::Null), "{answer}");
    assert_eq!(answer["not_indexed"], "not read: version control did not answer whether the sparse folder holds this path", "{answer}");
    assert_eq!(answer["symbols"], json!([]), "{answer}");
    assert!(sync.roots.lock().unwrap().is_empty());
}
