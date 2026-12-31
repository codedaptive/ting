// codechi:test rit
//! Index-state text and JSON answers and stale-source behavior through the tools' public handlers.

use serde_json::{json, Value};
use server_core::protocol::ToolResult;
use tool_explore::handlers::explore::handle_explore::handle_explore;
use tool_grep::handlers::grep::handle_grep::handle_grep;
use tool_nav::handlers::files::handle_files::handle_files;
use tool_nav::handlers::search::handle_search::handle_search;
use tool_node::handlers::node::handle_node::handle_node;
use tool_support::project::IndexedProject;

use crate::blast_repo::BlastRepo;
use crate::indexed_repo::IndexedRepo;

const SOURCE: &str = "pub fn target() { let marker = 7; }\n";
const OTHER: &str = "pub fn unrelated() { let other = 7; }\n";

fn repo(label: &str) -> IndexedRepo {
    IndexedRepo::new(label, &[("src/lib.rs", SOURCE), ("src/other.rs", OTHER)])
}

/// The repository the answers that edit nothing share, indexed once.
fn shared_repo() -> &'static IndexedRepo {
    IndexedRepo::shared("index-state-all", &[("src/lib.rs", SOURCE), ("src/other.rs", OTHER)])
}

fn stale(repo: &IndexedRepo, path: &str, original: &str) {
    stale_at(repo.root(), path, original);
}

fn stale_at(root: &std::path::Path, path: &str, original: &str) {
    let path = root.join(path);
    let modified = std::fs::metadata(&path).unwrap().modified().unwrap();
    let changed = original.replace("= 7", "= 8");
    assert_eq!(original.len(), changed.len());
    std::fs::write(&path, changed).unwrap();
    std::fs::OpenOptions::new().write(true).open(path).unwrap()
        .set_times(std::fs::FileTimes::new().set_modified(modified)).unwrap();
}

fn call(project: &IndexedProject, tool: &str, args: Value) -> ToolResult {
    let args = args.as_object().unwrap();
    match tool {
        "files" => handle_files(project, args, None),
        "search" => handle_search(project, args, None),
        "grep" => handle_grep(project, args, None),
        "node" => handle_node(project, args, None),
        "explore" => handle_explore(project, args, None),
        _ => panic!("unknown tool {tool}"),
    }
}

macro_rules! rows {
    ($runner:ident; $($name:ident: $args:expr),+ $(,)?) => {
        $(#[test] fn $name() { $runner($args); })+
    };
}

mod zit_index_state_all_answers_end_with_index_lines {
    use super::*;

    fn check((tool, args, evidence): (&str, Value, &str)) {
        let repo = shared_repo();
        let result = if tool == "suspects" {
            repo.call("suspects", args)
        } else {
            call(&repo.project(), tool, args)
        };
        assert!(!result.is_error, "{tool}: {:?}", result.content);
        let text = &result.content[0].text;
        assert!(text.contains(evidence), "{tool}: {text}");
        assert!(text.ends_with("\n\nIndex: no revision write 1"), "{tool}: {text}");
    }

    rows!(check;
        files: ("files", json!({"format":"flat"}), "src/lib.rs"),
        search_hit: ("search", json!({"query":"target"}), "src/lib.rs"),
        search_no_results: ("search", json!({"query":"zzmissingxyz"}), "No results"),
        grep_hit: ("grep", json!({"pattern":"marker"}), "src/lib.rs"),
        grep_no_match: ("grep", json!({"pattern":"zzmissingxyz"}), "zzmissingxyz"),
        suspects: ("suspects", json!({}), "suspect"),
        node_symbol: ("node", json!({"symbol":"target"}), "src/lib.rs"),
        node_symbol_not_found: ("node", json!({"symbol":"zzmissingxyz"}), "No symbol \"zzmissingxyz\" found in the index"),
        node_file_view: ("node", json!({"file":"src/lib.rs"}), "target"),
        explore: ("explore", json!({"query":"target"}), "src/lib.rs"),
    );
}

#[test]
fn zit_index_state_grep_json_missing_scope() {
    let repo = shared_repo();
    let result = call(&repo.project(), "grep", json!({"pattern":"marker", "json":true, "in":"missing"}));
    assert!(!result.is_error, "{:?}", result.content);
    let text = &result.content[0].text;
    let parsed = serde_json::from_str::<Value>(text);
    assert!(parsed.is_ok(), "expected JSON object, got: {text}");
    let value = parsed.unwrap();
    assert!(value["message"].as_str().unwrap().contains("nothing indexed under"));
    assert_eq!(value["indexState"], json!([{"folder":repo.root(), "revision":null, "writes":1}]));
    assert_eq!(value.as_object().unwrap().len(), 2, "{text}");
    assert!(value.get("completeness").is_none(), "{text}");
    assert!(value.get("staleFiles").is_none(), "{text}");
    assert!(text.starts_with("{\n  \"message\": "), "{text}");
    assert!(text.ends_with('}'), "{text}");
}

mod zit_index_state_all_refusals_have_no_index_line {
    use super::*;

    fn check((tool, args, evidence): (&str, Value, &str)) {
        let repo = shared_repo();
        let result = call(&repo.project(), tool, args);
        let text = &result.content[0].text;
        assert!(text.contains(evidence), "{tool}: {text}");
        assert!(!text.contains("Index:"), "{tool}: {text}");
        assert!(!text.contains("\"indexState\""), "{tool}: {text}");
    }

    rows!(check;
        search_no_query: ("search", json!({}), "query"),
        grep_no_pattern: ("grep", json!({}), "pattern"),
        grep_invalid_regex: ("grep", json!({"pattern":"("}), "invalid pattern"),
        grep_json_invalid_regex: ("grep", json!({"pattern":"(", "json":true}), "invalid pattern"),
        node_no_symbol_or_file: ("node", json!({}), "symbol"),
        explore_no_query: ("explore", json!({}), "query"),
    );
}

mod zit_index_state_all_stale_used_files_are_listed {
    use super::*;

    fn check((tool, args): (&str, Value)) {
        let repo = repo("all-stale-used");
        stale(&repo, "src/lib.rs", SOURCE);
        let result = call(&repo.project(), tool, args);
        assert!(!result.is_error, "{tool}: {:?}", result.content);
        let text = &result.content[0].text;
        assert!(text.contains("src/lib.rs"), "{tool}: {text}");
        assert!(text.ends_with("\n\nStale: src/lib.rs\nIndex: no revision write 1"), "{tool}: {text}");
    }

    rows!(check;
        search: ("search", json!({"query":"target"})),
        grep: ("grep", json!({"pattern":"marker"})),
        node_symbol: ("node", json!({"symbol":"target"})),
        node_file_view: ("node", json!({"file":"src/lib.rs"})),
        explore: ("explore", json!({"query":"target"})),
    );

    #[test]
    fn unused_file() {
        let repo = repo("all-stale-unused");
        stale(&repo, "src/other.rs", OTHER);
        let result = call(&repo.project(), "search", json!({"query":"target"}));
        assert!(!result.is_error, "{:?}", result.content);
        let text = &result.content[0].text;
        assert!(text.contains("src/lib.rs"), "{text}");
        assert!(!text.contains("Stale: src/other.rs"), "{text}");
        assert!(text.ends_with("\n\nIndex: no revision write 1"), "{text}");
    }
}

mod zit_index_state_all_stale_source_is_left_out {
    use super::*;

    fn check((tool, args): (&str, Value)) {
        let repo = repo("all-stale-source");
        stale(&repo, "src/lib.rs", SOURCE);
        let result = call(&repo.project(), tool, args);
        assert!(!result.is_error, "{tool}: {:?}", result.content);
        let text = &result.content[0].text;
        assert!(text.contains("src/lib.rs"), "{tool}: {text}");
        assert!(!text.contains("let marker = 8"), "{tool}: {text}");
        assert!(text.ends_with("\n\nStale: src/lib.rs\nIndex: no revision write 1"), "{tool}: {text}");
    }

    rows!(check;
        node_with_code: ("node", json!({"symbol":"target", "includeCode":true})),
        node_file_view: ("node", json!({"file":"src/lib.rs"})),
        explore: ("explore", json!({"query":"target"})),
    );
}

mod zit_index_state_json_answers {
    use super::*;

    fn check((tool, stale_file): (&str, bool)) {
        let repo = repo("json-answers");
        if stale_file {
            stale(&repo, "src/lib.rs", SOURCE);
        }
        let (name, args) = match tool {
            "grep" => ("grep", json!({"pattern":"marker", "json":true})),
            "suspects" => ("suspects", json!({"format":"json"})),
            _ => panic!("unknown tool {tool}"),
        };
        let result = repo.call(name, args);
        assert!(!result.is_error, "{:?}", result.content);
        let text = &result.content[0].text;
        let value: Value = serde_json::from_str(text).unwrap();
        assert!(text.ends_with('}'), "{text}");
        assert_eq!(value["indexState"], json!([{"folder":repo.root(), "revision":null, "writes":1}]));
        if stale_file {
            assert_eq!(value["staleFiles"], json!(["src/lib.rs"]));
            assert!(text.rfind("\"staleFiles\"").unwrap() > text.rfind("\"indexState\"").unwrap(), "{text}");
        } else {
            assert!(value.get("staleFiles").is_none(), "{text}");
        }
    }

    rows!(check;
        grep: ("grep", false),
        grep_stale: ("grep", true),
        suspects: ("suspects", false),
    );
}

mod zit_index_state_blast_answers {
    use super::*;

    const LIB: &str = "pub mod caller;\npub fn target() { let marker = 7; }\n";

    fn blast_repo() -> BlastRepo {
        let repo = BlastRepo::new("index-state");
        repo.write("src/lib.rs", &LIB.replace("= 7", "= 6"));
        repo.write("src/caller.rs", "pub fn caller() { crate::target(); }\n");
        repo.commit("initial");
        repo.write("src/lib.rs", LIB);
        repo.index();
        repo
    }

    fn check((format, stale_file): (&str, bool)) {
        let repo = blast_repo();
        if stale_file {
            stale_at(&repo.root, "src/lib.rs", LIB);
        }
        let text = repo.blast_text(json!({"format":format}), &[]);
        if format == "json" {
            let value: Value = serde_json::from_str(&text).unwrap();
            assert!(text.ends_with("}\n"), "{text}");
            assert_eq!(value["indexState"], json!([{"folder":repo.root, "revision":null, "writes":1}]));
            assert!(text.rfind("\"indexState\"").unwrap() > text.rfind("\"areas\"").unwrap(), "{text}");
            if stale_file {
                assert_eq!(value["staleFiles"], json!(["src/lib.rs"]));
                assert!(text.rfind("\"staleFiles\"").unwrap() > text.rfind("\"indexState\"").unwrap(), "{text}");
            } else {
                assert!(value.get("staleFiles").is_none(), "{text}");
            }
        } else if stale_file {
            assert!(text.ends_with("\n\nStale: src/lib.rs\nIndex: no revision write 1"), "{text}");
        } else {
            assert!(text.ends_with("\n\nIndex: no revision write 1"), "{text}");
        }
    }

    rows!(check;
        text: ("text", false),
        markdown: ("markdown", false),
        json: ("json", false),
        stale_text: ("text", true),
        stale_json: ("json", true),
    );

    fn refusal((args, evidence): (Value, &str)) {
        let repo = blast_repo();
        let text = repo.blast_text(args, &[]);
        assert!(text.contains(evidence), "{text}");
        assert!(!text.contains("Index:"), "{text}");
        assert!(!text.contains("\"indexState\""), "{text}");
    }

    rows!(refusal;
        unknown_base: (json!({"base":"no-such-branch"}), "no-such-branch"),
        bad_format: (json!({"format":"yaml"}), "format"),
    );
}
