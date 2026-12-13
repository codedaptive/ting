use crate::indexed_repo::IndexedRepo;
use crate::xiu_session::{call, symbol_tool, symbols_in_tool, ALPHA};
use serde_json::{json, Value};
use server_core::protocol::Tool;

#[test]
fn invalid_operands_are_refused_before_the_index_read() {
    let repo = IndexedRepo::new("symbol-refusals", &[("src/a.rs", ALPHA)]);
    for (tool, key) in [(&symbol_tool() as &dyn Tool, "symbol"), (&symbols_in_tool(), "file")] {
        for args in [json!({}), json!({(key):""}), json!({(key):42})] {
            let result = call(&repo, tool, args, None);
            assert!(result.is_error && !result.content[0].text.contains("indexState"));
        }
    }
}

#[test]
fn changes_with_the_same_size_and_timestamp_are_still_stale() {
    let repo = IndexedRepo::new("symbol-stamps", &[("src/a.rs", ALPHA)]);
    let path = repo.root().join("src/a.rs");
    let modified = std::fs::metadata(&path).unwrap().modified().unwrap();
    std::fs::write(&path, "fn alphi() {}\n").unwrap();
    std::fs::OpenOptions::new()
        .write(true)
        .open(path)
        .unwrap()
        .set_times(std::fs::FileTimes::new().set_modified(modified))
        .unwrap();
    for (tool, args) in [
        (&symbol_tool() as &dyn Tool, json!({"symbol":"src/a.rs::alpha"})),
        (&symbols_in_tool(), json!({"file":"src/a.rs"})),
    ] {
        let result = call(&repo, tool, args, None);
        let text = &result.content[0].text;
        let value: Value = serde_json::from_str(text).unwrap();
        assert_eq!(value["stale"], true);
        assert!(value.get("source").is_none());
        assert_eq!(value["staleFiles"], json!(["src/a.rs"]));
        assert!(text.find("indexState").unwrap() < text.find("staleFiles").unwrap());
    }
}

#[cfg(unix)]
#[test]
fn a_symlinked_root_preserves_the_file_key_and_source_hash() {
    let repo = IndexedRepo::new("symbols-link", &[("src/a.rs", ALPHA)]);
    let tmp = shared::test_support::TempDir::new("symbols-link-root");
    let link = tmp.join("link");
    std::os::unix::fs::symlink(repo.root(), &link).unwrap();
    let project = tool_support::project::IndexedProject::open(&link).unwrap();
    let args = json!({"file":"src/a.rs"});
    let result = tool_symbol::handlers::xiu_symbol::answer_symbols_in(&project, args.as_object().unwrap(), None);
    let value: Value = serde_json::from_str(&result.content[0].text).unwrap();
    assert_eq!(value["file"], "src/a.rs");
    assert_eq!(value["hash"], crate::xiu_session::ALPHA_HASH);
    assert_eq!(value["symbols"][0]["id"], "src/a.rs::alpha");
}
