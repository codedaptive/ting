use super::*;

pub(super) fn rit_a_synced_tree_counts_no_file_pending_and_is_fresh() {
    // Built as `ccting index` builds, recording HEAD, so the answer's state names that revision.
    let tmp = indexed_with("checkpoint-synced", Some(&::shared::git::default_vcs()));
    let root = tmp.path.join("repo");
    let (code, out, err) = checkpoint(&tmp, &["-j"], &root, &[]);
    assert_eq!(code, 0, "{out}{err}");
    let cp = json_line(&out);
    assert_eq!((cp["pending"].clone(), cp["fresh"].clone()), (Value::from(0), Value::Bool(true)), "{cp}");
    // A clean tree: git sees no change, so `dirtyHash` is null. The catch-up each hold open queues then writes no row,
    // and the two reads below name the same state (SPEC-ting-server rule 52).
    assert!(cp["dirtyHash"].is_null(), "{cp}");
    // SPEC-ting-server rule 53: the answer names the state it was read from, `indexState` last in JSON and the
    // `Index:` line last in text, the revision being the commit the index was built at.
    let keys: Vec<&str> = cp.as_object().unwrap().keys().map(String::as_str).collect();
    assert_eq!(keys.last().copied(), Some("indexState"), "{cp}");
    let head = Command::new("git").args(["rev-parse", "HEAD"]).current_dir(&root).output().unwrap();
    let head = String::from_utf8(head.stdout).unwrap().trim().to_string();
    let layer = &cp["indexState"][0];
    assert_eq!(layer["revision"], Value::from(head.as_str()), "{cp}");
    let writes = layer["writes"].as_u64().unwrap_or_else(|| panic!("{cp}"));
    let (code, text, err) = checkpoint(&tmp, &[], &root, &[]);
    assert_eq!(code, 0, "{text}{err}");
    assert_eq!(text.lines().last(), Some(format!("Index: {head} write {writes}").as_str()), "{text}");
}

pub(super) fn rit_one_edited_file_counts_one_pending_and_is_not_fresh() {
    let tmp = indexed("checkpoint-edit");
    let root = tmp.path.join("repo");
    std::fs::write(root.join("src/app/main.ts"), "export const x = 2;\n").unwrap();
    // Held so the server's builder cannot catch the edit up before the count.
    let lock = hold_writer_lock(&root);
    let (code, out, err) = checkpoint(&tmp, &["-j", root.to_str().unwrap()], &tmp.path, &[]);
    release_writer_lock_at_path(&lock);
    assert_eq!(code, 3, "{out}{err}");
    let cp = json_line(&out);
    assert_eq!((cp["pending"].clone(), cp["fresh"].clone()), (Value::from(1), Value::Bool(false)), "{cp}");
}

pub(super) fn rit_a_store_the_count_cannot_read_gives_pending_unknown() {
    let tmp = indexed("checkpoint-unreadable");
    let root = tmp.path.join("repo");
    let connection = rusqlite::Connection::open(database_path(&root)).unwrap();
    connection.execute_batch("DROP TABLE files;").unwrap();
    drop(connection);
    // Held so the server's builder cannot open the writer, whose open would recreate the dropped table empty.
    let lock = hold_writer_lock(&root);
    let (code, out, err) = checkpoint(&tmp, &["-j"], &root, &[]);
    release_writer_lock_at_path(&lock);
    assert_eq!(code, 3, "{out}{err}");
    let cp = json_line(&out);
    assert_eq!((cp["pending"].clone(), cp["fresh"].clone()), (Value::Null, Value::Bool(false)), "{cp}");
}

pub(super) fn zit_fresh_with_no_foreign_lock_syncs_the_edit_through_the_builder_and_is_fresh() {
    let tmp = indexed("checkpoint-fresh");
    let root = tmp.path.join("repo");
    std::fs::write(root.join("src/app/main.ts"), "export const x = 4;\n").unwrap();
    let (code, out, err) = checkpoint(&tmp, &["--fresh", "-j"], &root, &[("CCTING_FRESH_TIMEOUT_MS", "20000")]);
    assert_eq!(code, 0, "{out}{err}");
    let cp = json_line(&out);
    assert_eq!((cp["pending"].clone(), cp["fresh"].clone()), (Value::from(0), Value::Bool(true)), "{cp}");
}
