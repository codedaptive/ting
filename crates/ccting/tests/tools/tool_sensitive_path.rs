// codechi:test rit
//! Sensitive project paths through the public registry and real-home validator.
#![cfg(unix)]

use std::os::unix::fs::symlink;
use std::path::Path;
use std::sync::Mutex;

use serde_json::json;
use ::server_core::allowlist::ToolAllowlist;
use ::server_core::anchor::RepoAnchor;
use ::server_core::protocol::SessionCall;
use ::server_core::protocol::ToolCall;
use ::server_core::protocol::ToolResult;
use ::cli::registry::tool_registry;

use super::indexed_repo::IndexedRepo;

#[derive(Clone, Copy, Debug)]
enum EntryMode {
    Bare,
    SessionWithoutBuilder,
    SessionWithBuilder,
}

const ENTRY_MODES: [EntryMode; 3] = [
    EntryMode::Bare,
    EntryMode::SessionWithoutBuilder,
    EntryMode::SessionWithBuilder,
];

fn answer(repo: &IndexedRepo, tool: &str, path: &Path, mode: EntryMode) -> ToolResult {
    let call = ToolCall {
        project_path: path.to_path_buf(),
        focus: vec![],
        args: json!({"query": "needle", "pattern": "needle"})
            .as_object()
            .unwrap()
            .clone(),
        anchor: RepoAnchor {
            launch_dir: repo.root().to_path_buf(),
            root: repo.root().to_path_buf(),
            common_dir: None,
        },
        projects: repo.projects.clone(),
    };
    let registry = tool_registry();
    let tool = registry.get(tool).unwrap();
    match mode {
        EntryMode::Bare => tool.call(&call).unwrap(),
        EntryMode::SessionWithoutBuilder | EntryMode::SessionWithBuilder => {
            let slot = Mutex::new(None);
            let allowlist = ToolAllowlist::default();
            tool.call_in_session(
                &call,
                &SessionCall::new(
                    &slot,
                    matches!(mode, EntryMode::SessionWithBuilder),
                    &allowlist,
                ),
            )
            .unwrap()
        }
    }
}

fn repo() -> IndexedRepo {
    IndexedRepo::new("sensitive-path", &[("needle.rs", "pub fn needle() {}\n")])
}

fn assert_link_refused(tool: &str) {
    let repo = repo();
    let link = repo.root().join("system-link");
    symlink("/etc", &link).unwrap();
    let expected = format!(
        "Error: Refusing to operate on sensitive system directory: {} (resolves to {})",
        link.display(),
        std::fs::canonicalize("/etc").unwrap().display()
    );
    for mode in ENTRY_MODES {
        let result = answer(&repo, tool, &link, mode);
        assert!(result.is_error, "{tool} {mode:?}: {}", result.content[0].text);
        assert_eq!(result.content[0].text, expected, "{tool} {mode:?}");
    }
}

#[test]
fn rit_search_refuses_system_link() {
    assert_link_refused("search");
}

#[test]
fn rit_explore_session_refuses_system_link() {
    assert_link_refused("explore");
}

#[test]
fn rit_grep_refuses_system_link_at_shared_admission() {
    assert_link_refused("grep");
}

#[test]
fn rit_file_under_system_link_gets_the_folders_refusal() {
    if !Path::new("/etc/hosts").is_file() {
        return;
    }
    let repo = repo();
    let link = repo.root().join("system-link");
    symlink("/etc", &link).unwrap();
    let expected = format!(
        "Error: Refusing to operate on sensitive system directory: {} (resolves to {})",
        link.display(),
        std::fs::canonicalize("/etc").unwrap().display()
    );
    for tool in ["search", "explore", "grep"] {
        for mode in ENTRY_MODES {
            let folder = answer(&repo, tool, &link, mode);
            let file = answer(&repo, tool, &link.join("hosts"), mode);
            assert!(folder.is_error, "{tool} {mode:?}: {}", folder.content[0].text);
            assert!(file.is_error, "{tool} {mode:?}: {}", file.content[0].text);
            assert_eq!(folder.content[0].text, expected, "{tool} {mode:?} folder");
            assert_eq!(file.content[0].text, expected, "{tool} {mode:?} file");
        }
    }
}

#[test]
fn rit_normal_project_answers_with_real_results() {
    let repo = repo();
    for tool in ["search", "explore", "grep"] {
        for mode in ENTRY_MODES {
            let result = answer(&repo, tool, repo.root(), mode);
            assert!(!result.is_error, "{tool} {mode:?}: {}", result.content[0].text);
            assert!(
                result.content[0].text.contains("needle"),
                "{tool} {mode:?}: {}",
                result.content[0].text
            );
        }
    }
}

#[test]
fn rit_missing_project_path_walks_up_and_answers() {
    let repo = repo();
    for tool in ["search", "explore", "grep"] {
        for mode in ENTRY_MODES {
            let result = answer(&repo, tool, &repo.root().join("missing/deeper"), mode);
            assert!(!result.is_error, "{tool} {mode:?}: {}", result.content[0].text);
            assert!(
                result.content[0].text.contains("needle"),
                "{tool} {mode:?}: {}",
                result.content[0].text
            );
        }
    }
}
