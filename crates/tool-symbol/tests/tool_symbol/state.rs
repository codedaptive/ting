use crate::indexed_repo::IndexedRepo;
use crate::xiu_session::{call, ALPHA};
use serde_json::{json, Value};
use tool_symbol::handlers::xiu_symbol::{answer_symbol, answer_symbols_in};

#[test]
fn invalid_operands_are_refused_before_the_index_read() {
    let repo = IndexedRepo::new("symbol-refusals", &[("src/a.rs", ALPHA)]);
    for key in ["symbol", "file"] {
        for args in [json!({}), json!({(key):""}), json!({(key):42})] {
            let result = match key {
                "symbol" => answer_symbol(&repo.project, args.as_object().unwrap(), None),
                _ => answer_symbols_in(&repo.project, args.as_object().unwrap(), None),
            };
            assert!(result.is_error && !result.content[0].text.contains("indexState"));
        }
    }
}

#[test]
fn changes_with_the_same_size_and_timestamp_are_still_stale() {
    let mut repo = IndexedRepo::new("symbol-stamps", &[("src/a.rs", ALPHA)]);
    let path = repo.root().join("src/a.rs");
    let modified = std::fs::metadata(&path).unwrap().modified().unwrap();
    std::fs::write(repo.dir.join("src/a.rs"), "fn alphi() {}\n").unwrap();
    repo.project.put("src/a.rs", "fn alphi() {}\n");
    std::fs::OpenOptions::new()
        .write(true)
        .open(path)
        .unwrap()
        .set_times(std::fs::FileTimes::new().set_modified(modified))
        .unwrap();
    for args in [json!({"symbol":"src/a.rs::alpha"}), json!({"file":"src/a.rs"})] {
        let result = call(&repo, args, None);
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
    let mut repo = IndexedRepo::new("symbols-link", &[("src/a.rs", ALPHA)]);
    let tmp = shared::test_support::TempDir::new("symbols-link-root");
    let link = tmp.join("link");
    std::os::unix::fs::symlink(repo.root(), &link).unwrap();
    repo.project.root = link;
    let args = json!({"file":"src/a.rs"});
    let result = tool_symbol::handlers::xiu_symbol::answer_symbols_in(&repo.project, args.as_object().unwrap(), None);
    let value: Value = serde_json::from_str(&result.content[0].text).unwrap();
    assert_eq!(value["file"], "src/a.rs");
    assert_eq!(value["hash"], crate::xiu_session::ALPHA_HASH);
    assert_eq!(value["symbols"][0]["id"], "src/a.rs::alpha");
}
