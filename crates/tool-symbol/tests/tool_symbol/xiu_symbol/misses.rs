use super::*;

#[test]
fn zit_symbol_missing_bare_name_does_not_catch_up() {
    let mut repo = IndexedRepo::new("xiu-symbol-missing-bare", &[("src/a.rs", ALPHA)]);
    std::fs::write(repo.dir.join("src/a.rs"), "fn alpha() {}\nfn gamma() {}\n").unwrap();
    repo.project.put("src/a.rs", "fn alpha() {}\nfn gamma() {}\n");
    let sync = MissedFreshSync::new(Ok(0));
    let result = call(&repo, json!({"symbol":"unfindable_symbol_xyz"}), Some(&sync));
    assert!(!result.is_error);
    assert_eq!(
        serde_json::from_str::<Value>(&result.content[0].text).ok(),
        Some(json!({
            "candidates":[], "not_found":"No symbol named \"unfindable_symbol_xyz\" in the index.",
            "indexState":index_state(&repo, 1)
        }))
    );
    assert!(sync.roots.lock().unwrap().is_empty());
}

#[test]
fn zit_symbol_missing_name_suggests_near_name() {
    let repo = IndexedRepo::new("xiu-symbol-suggestion", &[("src/a.rs", "fn renderPage() {}\n")]);
    let answer: Value = serde_json::from_str(&text(&repo, json!({"symbol":"render"}), None)).unwrap();
    assert_eq!(
        answer,
        json!({"candidates":[],
        "not_found":"No symbol named \"render\" in the index. Did you mean: renderPage?",
        "indexState":index_state(&repo, 1)})
    );
}

fn check_noncanonical_id(label: &str, absolute: bool) {
    let repo = IndexedRepo::new(label, &[("src/a.rs", ALPHA)]);
    let query = if absolute {
        format!("{}::alpha", repo.root().join("src/a.rs").display())
    } else {
        "./src/a.rs::alpha".to_string()
    };
    let sync = MissedFreshSync::new(Ok(0));
    let answer: Value = serde_json::from_str(&text(&repo, json!({"symbol":query}), Some(&sync))).unwrap();
    assert!(sync.roots.lock().unwrap().is_empty(), "{label}");
    assert_eq!(answer.as_object().unwrap().len(), 3, "{label}");
    assert_eq!(answer["candidates"], json!([]), "{label}");
    assert_eq!(answer["indexState"], index_state(&repo, 1), "{label}");
    let message = answer["not_found"].as_str().unwrap();
    let prefix = format!("No symbol named \"{query}\" in the index.");
    let suffix = message.strip_prefix(&prefix).unwrap();
    assert!(
        suffix.is_empty() || (suffix.starts_with(" Did you mean: ") && suffix.ends_with('?')),
        "{label}: {message}"
    );
}

#[test]
fn zit_symbol_id_dot_relative_reads_as_name() {
    check_noncanonical_id("xiu-symbol-dot-relative", false);
}

#[test]
fn zit_symbol_id_absolute_reads_as_name() {
    check_noncanonical_id("xiu-symbol-absolute", true);
}

#[test]
fn zit_symbol_id_unindexed_file() {
    let mut repo = IndexedRepo::new("xiu-symbol-unindexed", &[("src/a.rs", ALPHA)]);
    std::fs::write(repo.dir.join("notes.xiuasset"), "asset content\n").unwrap();
    repo.project.put("notes.xiuasset", "asset content\n");
    let sync = MissedFreshSync::new(Ok(0));
    let file_answer: Value = serde_json::from_str(&text(
        &repo,
        json!({"file":"notes.xiuasset"}),
        Some(&sync),
    ))
    .unwrap();
    let words = file_answer["not_indexed"].as_str().unwrap();
    assert!(!words.is_empty());
    let answer: Value = serde_json::from_str(&text(
        &repo,
        json!({"symbol":"notes.xiuasset::Foo"}),
        Some(&sync),
    ))
    .unwrap();
    assert_eq!(
        answer,
        json!({"id":"notes.xiuasset::Foo", "file":"notes.xiuasset",
        "hash":"5f30e1c6d1ef785ed8c4b312e0aaed02c29c84cf4e4a590138bcb88284c554f2", "not_indexed":words,
        "indexState":index_state(&repo, 1)})
    );
    assert!(sync.roots.lock().unwrap().is_empty());
}

fn check_deleted_id(label: &str, caught: bool) {
    let repo = IndexedRepo::new(label, &[("src/a.rs", ALPHA)]);
    std::fs::remove_file(repo.root().join("src/a.rs")).unwrap();
    let syncing = SyncingFreshSync(Default::default(), &repo);
    let missed = MissedFreshSync::new(Ok(0));
    let sync: &dyn ::tool_protocol::FreshSync = if caught { &syncing } else { &missed };
    let answer: Value =
        serde_json::from_str(&text(&repo, json!({"symbol":"src/a.rs::alpha"}), Some(sync))).unwrap();
    if caught {
        assert_eq!(*syncing.0.lock().unwrap(), [repo.root().to_path_buf()], "{label}");
    } else {
        assert_eq!(*missed.roots.lock().unwrap(), [repo.root().to_path_buf()], "{label}");
    }
    // A caught-up sync removes the file and finishes a job; a missed one leaves the build's count (rule 52) and the
    // file's record, so the id's file, gone from disk, is listed stale (rules 33 and 53).
    let mut expected = json!({"candidates":[], "not_found":"No symbol named \"src/a.rs::alpha\" in the index.",
        "indexState":index_state(&repo, if caught { 2 } else { 1 })});
    if !caught {
        expected["staleFiles"] = json!(["src/a.rs"]);
    }
    assert_eq!(answer, expected, "{label}");
}

#[test]
fn zit_symbol_id_deleted_caught_up() {
    check_deleted_id("xiu-symbol-deleted-caught", true);
}

#[test]
fn zit_symbol_id_deleted_past_bound() {
    check_deleted_id("xiu-symbol-deleted-missed", false);
}

#[test]
fn zit_symbol_non_utf8_raw_offsets() {
    let mut repo = IndexedRepo::new("xiu-symbol-invalid", &[("src/a.rs", "/* � */ fn after() {}\n")]);
    std::fs::write(repo.dir.join("src/a.rs"), b"/* \xe2\x82 */ fn after() {}\n").unwrap();
    repo.project.put("src/a.rs", b"/* \xe2\x82 */ fn after() {}\n");
    let answer: Value = serde_json::from_str(&text(&repo, json!({"symbol":"after"}), None)).unwrap();
    assert_eq!(
        answer,
        json!({"id":"src/a.rs::after", "name":"after", "kind":"function", "file":"src/a.rs",
        "start_line":1, "end_line":1, "start_byte":9, "end_byte":22,
        "hash":"0a80e8c72018c42bbed51007da38a424f461c9ac507131d6afac1649a9fc77a2", "source":"fn after() {}",
        "indexState":index_state(&repo, 1)})
    );
}
