// codechi:test zit
use ::repo_state::Vcs;
use ::tool_support::checkpoint::{BudgetedSync, FreshBudget};
use ::tool_support::project::IndexedProject;
use ::tool_symbol::handlers::xiu_symbol::{answer_symbol, answer_symbols_in};
use serde_json::{json, Value};

use crate::indexed_repo::IndexedRepo;
use crate::xiu_session::MissedFreshSync;

fn broken_overlay(repo: &IndexedRepo, top: &::shared::test_support::TempDir) -> IndexedProject {
    let output = std::process::Command::new("git")
        .current_dir(&top.path)
        .args(["init", "-q"])
        .output()
        .unwrap();
    assert!(output.status.success());
    std::fs::create_dir_all(top.path.join("src")).unwrap();
    std::fs::write(top.path.join("src/a.rs"), "fn alpha() { disk(); }\n").unwrap();
    let layer = ::store::LayeredStore::create(
        &::store::location::database_path(&top.path),
        Box::new(
            ::store::Store::open_reader(&::store::location::database_path(repo.root())).unwrap(),
        ),
    )
    .unwrap();
    drop(layer);
    let project = IndexedProject::open_overlay(&top.path, &[repo.root().to_path_buf()]).unwrap();
    std::fs::write(top.path.join(".git/config"), "[broken\n").unwrap();
    assert!(matches!(
        ::shared::git::default_vcs().working_copy_root(&top.path),
        Err(::repo_state::VcsError::Failed(_)) | Err(::repo_state::VcsError::Unavailable)
    ));
    project
}

#[test]
fn zit_layered_symbol_id_unknown_failed_top_is_not_read() {
    let repo = IndexedRepo::new("symbol-layered-unknown", &[("src/a.rs", "fn alpha() {}\n")]);
    let top = ::shared::test_support::TempDir::new("symbol-layered-top");
    let project = broken_overlay(&repo, &top);
    let sync = MissedFreshSync::new(Ok(0));
    let args = json!({"symbol": "src/a.rs::alpha"});
    let response = answer_symbol(
        &project,
        args.as_object().unwrap(),
        Some(BudgetedSync {
            sync: &sync,
            budget: FreshBudget::start(30_000),
        }),
    );
    assert!(!response.is_error, "{:?}", response.content);
    let answer: Value = serde_json::from_str(&response.content[0].text).unwrap();
    assert_eq!(answer.get("hash"), Some(&Value::Null), "{answer}");
    assert_eq!(
        answer["not_indexed"],
        "not read: version control did not answer whether the sparse folder holds this path",
        "{answer}"
    );
    assert_eq!(answer.get("source"), None, "{answer}");
    assert!(sync.roots.lock().unwrap().is_empty());
}

#[test]
fn zit_layered_symbols_in_unknown_membership_reads_view() {
    let repo = IndexedRepo::new(
        "symbols-in-view-unknown",
        &[("src/a.rs", "fn alpha() {}\n")],
    );
    let top = ::shared::test_support::TempDir::new("symbols-in-view-top");
    std::fs::create_dir_all(top.path.join("src")).unwrap();
    std::fs::create_dir_all(top.path.join("inside")).unwrap();
    std::fs::write(top.path.join("src/a.rs"), "fn alpha() {}\n").unwrap();
    std::fs::write(top.path.join("inside/a.rs"), "fn inside() {}\n").unwrap();
    for args in [
        &["init", "-q"][..],
        &["add", "src/a.rs", "inside/a.rs"],
        &[
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
            "commit",
            "-qm",
            "fixture",
        ],
        &["sparse-checkout", "set", "inside"],
    ] {
        let output = std::process::Command::new("git")
            .current_dir(&top.path)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .args(args)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    std::fs::create_dir_all(top.path.join("src")).unwrap();
    std::fs::write(top.path.join("src/a.rs"), "fn disk_only() {}\n").unwrap();
    let layer = ::store::LayeredStore::create(
        &::store::location::database_path(&top.path),
        Box::new(
            ::store::Store::open_reader(&::store::location::database_path(repo.root())).unwrap(),
        ),
    )
    .unwrap();
    drop(layer);
    let project = IndexedProject::open_overlay(&top.path, &[repo.root().to_path_buf()]).unwrap();
    let patterns = top.path.join(".git/info/sparse-checkout");
    std::fs::remove_file(&patterns).unwrap();
    std::fs::create_dir(&patterns).unwrap();
    let vcs = ::shared::git::default_vcs();
    assert!(vcs.working_copy_root(&top.path).is_ok());
    assert!(vcs.sparse_leaves_out(&top.path, "src/a.rs").is_err());
    assert!(vcs.revision(&top.path).is_ok());
    let sync = MissedFreshSync::new(Ok(0));
    let args = json!({"file": "src/a.rs"});
    let response = answer_symbols_in(
        &project,
        args.as_object().unwrap(),
        Some(BudgetedSync {
            sync: &sync,
            budget: FreshBudget::start(30_000),
        }),
    );
    assert!(!response.is_error, "{:?}", response.content);
    let answer: Value = serde_json::from_str(&response.content[0].text).unwrap();
    assert_eq!(answer["file"], "src/a.rs", "{answer}");
    assert_eq!(
        answer["hash"], "960b7ddc8ead20ef925e0e6ceedba3fcc8a872cf3e7c6b354620455014dd487a",
        "{answer}"
    );
    assert_eq!(answer.get("not_indexed"), None, "{answer}");
    assert_ne!(answer.get("stale"), Some(&json!(true)), "{answer}");
    let symbols = answer["symbols"].as_array().unwrap();
    assert_eq!(symbols.len(), 1, "{answer}");
    assert_eq!(symbols[0]["id"], "src/a.rs::alpha", "{answer}");
    assert_eq!(symbols[0]["name"], "alpha", "{answer}");
    assert_eq!(symbols[0]["kind"], "function", "{answer}");
    assert!(sync.roots.lock().unwrap().is_empty());
}

#[test]
fn zit_layered_symbols_in_left_out_path_reads_view_not_stray_file() {
    let repo = IndexedRepo::new(
        "symbols-in-left-base",
        &[("outside/b.rs", "fn alpha() {}\n")],
    );
    let top = ::shared::test_support::TempDir::new("symbols-in-left-top");
    for (path, text) in [
        ("outside/b.rs", "fn alpha() {}\n"),
        ("inside/a.rs", "fn inside() {}\n"),
    ] {
        let file = top.path.join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    }
    for args in [
        &["init", "-q"][..],
        &["add", "outside/b.rs", "inside/a.rs"],
        &[
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
            "commit",
            "-qm",
            "fixture",
        ],
        &["sparse-checkout", "set", "inside"],
    ] {
        let output = std::process::Command::new("git")
            .current_dir(&top.path)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .args(args)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    assert!(!top.path.join("outside/b.rs").exists());
    std::fs::create_dir_all(top.path.join("outside")).unwrap();
    std::fs::write(top.path.join("outside/b.rs"), "fn disk_only() {}\n").unwrap();
    let layer = ::store::LayeredStore::create(
        &::store::location::database_path(&top.path),
        Box::new(
            ::store::Store::open_reader(&::store::location::database_path(repo.root())).unwrap(),
        ),
    )
    .unwrap();
    drop(layer);
    let project = IndexedProject::open_overlay(&top.path, &[repo.root().to_path_buf()]).unwrap();
    assert!(matches!(
        ::shared::git::default_vcs().sparse_leaves_out(&top.path, "outside/b.rs"),
        Ok(true)
    ));
    let sync = MissedFreshSync::new(Ok(0));
    let args = json!({"file": "outside/b.rs"});
    let response = answer_symbols_in(
        &project,
        args.as_object().unwrap(),
        Some(BudgetedSync {
            sync: &sync,
            budget: FreshBudget::start(30_000),
        }),
    );
    assert!(!response.is_error, "{:?}", response.content);
    let answer: Value = serde_json::from_str(&response.content[0].text).unwrap();
    assert_eq!(answer["file"], "outside/b.rs", "{answer}");
    assert_eq!(
        answer["hash"], "960b7ddc8ead20ef925e0e6ceedba3fcc8a872cf3e7c6b354620455014dd487a",
        "{answer}"
    );
    assert_eq!(answer.get("not_indexed"), None, "{answer}");
    assert_ne!(answer.get("stale"), Some(&json!(true)), "{answer}");
    let symbols = answer["symbols"].as_array().unwrap();
    assert_eq!(symbols.len(), 1, "{answer}");
    assert_eq!(symbols[0]["id"], "outside/b.rs::alpha", "{answer}");
    assert_eq!(symbols[0]["name"], "alpha", "{answer}");
    assert_eq!(symbols[0]["kind"], "function", "{answer}");
    assert!(!response.content[0].text.contains("disk_only"), "{answer}");
    assert!(sync.roots.lock().unwrap().is_empty());
}

#[test]
fn zit_layered_symbol_unknown_membership_reads_view() {
    let repo = IndexedRepo::new("symbol-view-unknown", &[("src/a.rs", "fn alpha() {}\n")]);
    let top = ::shared::test_support::TempDir::new("symbol-view-top");
    std::fs::create_dir_all(top.path.join("src")).unwrap();
    std::fs::create_dir_all(top.path.join("inside")).unwrap();
    std::fs::write(top.path.join("src/a.rs"), "fn alpha() {}\n").unwrap();
    std::fs::write(top.path.join("inside/a.rs"), "fn inside() {}\n").unwrap();
    for args in [
        &["init", "-q"][..],
        &["add", "src/a.rs", "inside/a.rs"],
        &[
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
            "commit",
            "-qm",
            "fixture",
        ],
        &["sparse-checkout", "set", "inside"],
    ] {
        let output = std::process::Command::new("git")
            .current_dir(&top.path)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .args(args)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    std::fs::create_dir_all(top.path.join("src")).unwrap();
    std::fs::write(top.path.join("src/a.rs"), "fn disk_only() {}\n").unwrap();
    let layer = ::store::LayeredStore::create(
        &::store::location::database_path(&top.path),
        Box::new(
            ::store::Store::open_reader(&::store::location::database_path(repo.root())).unwrap(),
        ),
    )
    .unwrap();
    drop(layer);
    let project = IndexedProject::open_overlay(&top.path, &[repo.root().to_path_buf()]).unwrap();
    let patterns = top.path.join(".git/info/sparse-checkout");
    std::fs::remove_file(&patterns).unwrap();
    std::fs::create_dir(&patterns).unwrap();
    let vcs = ::shared::git::default_vcs();
    assert!(vcs.working_copy_root(&top.path).is_ok());
    assert!(vcs.sparse_leaves_out(&top.path, "src/a.rs").is_err());
    assert!(vcs.revision(&top.path).is_ok());
    let sync = MissedFreshSync::new(Ok(0));
    for query in ["alpha", "src/a.rs::alpha"] {
        let args = json!({"symbol": query});
        let response = answer_symbol(
            &project,
            args.as_object().unwrap(),
            Some(BudgetedSync {
                sync: &sync,
                budget: FreshBudget::start(30_000),
            }),
        );
        assert!(!response.is_error, "{query}: {:?}", response.content);
        let answer: Value = serde_json::from_str(&response.content[0].text).unwrap();
        assert_eq!(answer["id"], "src/a.rs::alpha", "{query}: {answer}");
        assert_eq!(
            answer["hash"], "960b7ddc8ead20ef925e0e6ceedba3fcc8a872cf3e7c6b354620455014dd487a",
            "{query}: {answer}"
        );
        assert_eq!(answer["source"], "fn alpha() {}", "{query}: {answer}");
        assert_eq!(answer.get("not_indexed"), None, "{query}: {answer}");
        assert_ne!(answer.get("stale"), Some(&json!(true)), "{query}: {answer}");
    }
    assert!(sync.roots.lock().unwrap().is_empty());
}

#[test]
fn zit_layered_symbols_in_unknown_failed_top_is_not_read() {
    let repo = IndexedRepo::new(
        "symbols-in-layered-unknown",
        &[("src/a.rs", "fn alpha() {}\n")],
    );
    let top = ::shared::test_support::TempDir::new("symbols-in-layered-top");
    let project = broken_overlay(&repo, &top);
    let sync = MissedFreshSync::new(Ok(0));
    let args = json!({"file": "src/a.rs"});
    let response = answer_symbols_in(
        &project,
        args.as_object().unwrap(),
        Some(BudgetedSync {
            sync: &sync,
            budget: FreshBudget::start(30_000),
        }),
    );
    assert!(!response.is_error, "{:?}", response.content);
    let answer: Value = serde_json::from_str(&response.content[0].text).unwrap();
    assert_eq!(answer["file"], "src/a.rs", "{answer}");
    assert_eq!(answer.get("hash"), Some(&Value::Null), "{answer}");
    assert_eq!(
        answer["not_indexed"],
        "not read: version control did not answer whether the sparse folder holds this path",
        "{answer}"
    );
    assert_eq!(answer["symbols"], json!([]), "{answer}");
    assert_eq!(answer.get("not_found"), None, "{answer}");
    assert!(sync.roots.lock().unwrap().is_empty());
}

fn symbol_id_in_an_unrecorded_left_out_file_is_not_read(layered: bool) {
    let repo = IndexedRepo::new("symbol-left-out", &[("inside/a.rs", "fn alpha() {}\n")]);
    let top = ::shared::test_support::TempDir::new("symbol-left-out-top");
    let root = if layered {
        top.path.as_path()
    } else {
        repo.root()
    };
    for (path, text) in [
        ("inside/a.rs", "fn alpha() {}\n"),
        ("outside/b.rs", "fn committed() {}\n"),
    ] {
        let file = root.join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    }
    for args in [
        &["init", "-q"][..],
        &["add", "inside/a.rs", "outside/b.rs"],
        &[
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
            "commit",
            "-qm",
            "fixture",
        ],
        &["sparse-checkout", "set", "inside"],
    ] {
        let output = std::process::Command::new("git")
            .current_dir(root)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .args(args)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    assert!(!root.join("outside/b.rs").exists());
    std::fs::create_dir_all(root.join("outside")).unwrap();
    std::fs::write(root.join("outside/b.rs"), "fn beta() { stray(); }\n").unwrap();
    let project = if layered {
        let layer = ::store::LayeredStore::create(
            &::store::location::database_path(root),
            Box::new(
                ::store::Store::open_reader(&::store::location::database_path(repo.root()))
                    .unwrap(),
            ),
        )
        .unwrap();
        drop(layer);
        IndexedProject::open_overlay(root, &[repo.root().to_path_buf()]).unwrap()
    } else {
        IndexedProject::open(root).unwrap()
    };
    if layered {
        std::fs::write(root.join(".git/HEAD"), "ref: refs/heads/missing\n").unwrap();
    }
    let vcs = ::shared::git::default_vcs();
    assert!(vcs.working_copy_root(root).is_ok(), "layered={layered}");
    assert!(
        matches!(vcs.sparse_leaves_out(root, "outside/b.rs"), Ok(true)),
        "layered={layered}"
    );
    if layered {
        assert!(vcs.revision(root).is_err());
    }
    let sync = MissedFreshSync::new(Ok(0));
    let args = json!({"symbol": "outside/b.rs::beta"});
    let response = answer_symbol(
        &project,
        args.as_object().unwrap(),
        Some(BudgetedSync {
            sync: &sync,
            budget: FreshBudget::start(30_000),
        }),
    );
    assert!(
        !response.is_error,
        "layered={layered}: {:?}",
        response.content
    );
    let answer: Value = serde_json::from_str(&response.content[0].text).unwrap();
    assert_eq!(
        answer["id"], "outside/b.rs::beta",
        "layered={layered}: {answer}"
    );
    assert_eq!(
        answer["file"], "outside/b.rs",
        "layered={layered}: {answer}"
    );
    assert_eq!(
        answer.get("hash"),
        Some(&Value::Null),
        "layered={layered}: {answer}"
    );
    assert_eq!(
        answer["not_indexed"],
        ::tool_support::handlers::xiu::NOT_INDEXED,
        "layered={layered}: {answer}"
    );
    assert_eq!(answer.get("source"), None, "layered={layered}: {answer}");
    assert!(sync.roots.lock().unwrap().is_empty());
}

#[test]
fn zit_flat_symbol_id_in_an_unrecorded_left_out_file_is_not_read() {
    symbol_id_in_an_unrecorded_left_out_file_is_not_read(false);
}

#[test]
fn zit_layered_symbol_id_in_an_unrecorded_left_out_file_is_not_read() {
    symbol_id_in_an_unrecorded_left_out_file_is_not_read(true);
}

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
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    std::fs::write(repo.root().join("src/b.rs"), "fn beta() {}\n").unwrap();
    let project = IndexedProject::open(repo.root()).unwrap();
    std::fs::write(repo.root().join(".git/config"), "[broken\n").unwrap();
    let result = ::shared::git::default_vcs().working_copy_root(repo.root());
    assert!(
        matches!(
            result,
            Err(::repo_state::VcsError::Failed(_)) | Err(::repo_state::VcsError::Unavailable)
        ),
        "{result:?}"
    );
    let sync = MissedFreshSync::new(Ok(0));
    let args = json!({"symbol": "src/b.rs::beta"});
    let response = answer_symbol(
        &project,
        args.as_object().unwrap(),
        Some(BudgetedSync {
            sync: &sync,
            budget: FreshBudget::start(30_000),
        }),
    );
    assert!(!response.is_error, "{:?}", response.content);
    let answer: Value = serde_json::from_str(&response.content[0].text).unwrap();
    assert_eq!(answer.get("hash"), Some(&Value::Null), "{answer}");
    assert_eq!(
        answer["not_indexed"],
        "not read: version control did not answer whether the sparse folder holds this path",
        "{answer}"
    );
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
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    std::fs::write(repo.root().join("src/a.rs"), "fn alpha() { changed(); }\n").unwrap();
    repo
}

fn assert_no_disk_symbol_data(value: &Value) {
    match value {
        Value::Object(fields) => {
            assert!(!fields.contains_key("source"), "{value}");
            assert_ne!(
                fields.get("hash"),
                Some(&json!(
                    "29eca62946fc350392e10f18679618efd5dd118876912a46b5cc689fdd673ded"
                )),
                "{value}"
            );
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
    assert!(
        matches!(
            result,
            Err(::repo_state::VcsError::Failed(_)) | Err(::repo_state::VcsError::Unavailable)
        ),
        "{result:?}"
    );
    let sync = MissedFreshSync::new(Ok(0));
    let args = json!({"symbol": "alpha"});
    let response = answer_symbol(
        &project,
        args.as_object().unwrap(),
        Some(BudgetedSync {
            sync: &sync,
            budget: FreshBudget::start(30_000),
        }),
    );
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
    assert!(
        matches!(
            result,
            Err(::repo_state::VcsError::Failed(_)) | Err(::repo_state::VcsError::Unavailable)
        ),
        "{result:?}"
    );
    let sync = MissedFreshSync::new(Ok(0));
    let args = json!({"file": "src/a.rs"});
    let response = answer_symbols_in(
        &project,
        args.as_object().unwrap(),
        Some(BudgetedSync {
            sync: &sync,
            budget: FreshBudget::start(30_000),
        }),
    );
    assert!(!response.is_error, "{:?}", response.content);
    let answer: Value = serde_json::from_str(&response.content[0].text).unwrap();
    assert_eq!(answer.get("hash"), Some(&Value::Null), "{answer}");
    assert_eq!(
        answer["not_indexed"],
        "not read: version control did not answer whether the sparse folder holds this path",
        "{answer}"
    );
    assert_eq!(answer["symbols"], json!([]), "{answer}");
    assert!(sync.roots.lock().unwrap().is_empty());
}
