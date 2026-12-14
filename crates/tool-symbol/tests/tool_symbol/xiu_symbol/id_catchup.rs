use super::*;

enum IdCatchup {
    Caught,
    Failed,
    Contended,
    Zero,
    Bare,
}

fn check_symbol_id_catchup(label: &str, new_file: bool, mode: IdCatchup) {
    let mut repo = IndexedRepo::new(label, &[("src/a.rs", ALPHA)]);
    let (file, bytes, id, hash, fresh_answer) = if new_file {
        (
            "src/b.rs",
            "fn beta() {}\n",
            "src/b.rs::beta",
            "d248215ef33d0152847035d9896112659f89540d09c94c471a71f282ae923489",
            json!({"id":"src/b.rs::beta", "name":"beta", "kind":"function", "file":"src/b.rs",
             "start_line":1, "end_line":1, "start_byte":0, "end_byte":12,
             "hash":"d248215ef33d0152847035d9896112659f89540d09c94c471a71f282ae923489", "source":"fn beta() {}",
             "indexState":index_state(&repo, 2)}),
        )
    } else {
        (
            "src/a.rs",
            "fn alpha() {}\nfn gamma() {}\n",
            "src/a.rs::gamma",
            "919ff75412f0cc2da796d76d241011f1431e2dc601b950c1906ddf2a547f1737",
            json!({"id":"src/a.rs::gamma", "name":"gamma", "kind":"function", "file":"src/a.rs",
             "start_line":2, "end_line":2, "start_byte":14, "end_byte":27,
             "hash":"919ff75412f0cc2da796d76d241011f1431e2dc601b950c1906ddf2a547f1737", "source":"fn gamma() {}",
             "indexState":index_state(&repo, 2)}),
        )
    };
    std::fs::write(repo.dir.join(file), bytes).unwrap();
    repo.project.put(file, bytes);
    let syncing = SyncingFreshSync(Default::default(), &repo);
    let missed = match mode {
        IdCatchup::Failed => Some(MissedFreshSync::new(Err(FreshSyncError::Failed("missed".into())))),
        IdCatchup::Contended => Some(MissedFreshSync::new(Err(FreshSyncError::LockContended("held".into())))),
        IdCatchup::Zero => Some(MissedFreshSync::new(Ok(0))),
        _ => None,
    };
    let sync: Option<&dyn ::tool_protocol::FreshSync> = match mode {
        IdCatchup::Caught => Some(&syncing),
        _ => missed
            .as_ref()
            .map(|sync| sync as &dyn ::tool_protocol::FreshSync),
    };
    let expected = match mode {
        IdCatchup::Caught => fresh_answer,
        // A new file has no index copy to differ from, so only the indexed file is listed stale (rule 53).
        _ if new_file => json!({"id":id, "file":file, "hash":hash, "stale":true, "indexState":index_state(&repo, 1)}),
        _ => json!({"id":id, "file":file, "hash":hash, "stale":true, "indexState":index_state(&repo, 1),
            "staleFiles":[file]}),
    };
    let answer = text(&repo, json!({"symbol":id}), sync);
    assert_eq!(
        serde_json::from_str::<Value>(&answer).ok(),
        Some(expected),
        "{label}: {answer}"
    );
    if let IdCatchup::Caught = mode {
        assert_eq!(*syncing.0.lock().unwrap(), [repo.root().to_path_buf()], "{label}");
    }
    if let Some(sync) = missed {
        assert_eq!(*sync.roots.lock().unwrap(), [repo.root().to_path_buf()], "{label}");
    }
}

#[test]
fn id_catchup_rereads_an_indexed_file() {
    check_symbol_id_catchup("indexed-caught", false, IdCatchup::Caught);
}

#[test]
fn id_catchup_indexes_a_new_file() {
    check_symbol_id_catchup("new-caught", true, IdCatchup::Caught);
}

#[test]
fn a_failed_sync_withholds_source_for_indexed_and_new_files() {
    check_symbol_id_catchup("indexed-failed", false, IdCatchup::Failed);
    check_symbol_id_catchup("new-failed", true, IdCatchup::Failed);
}

#[test]
fn lock_contention_withholds_source_for_indexed_and_new_files() {
    check_symbol_id_catchup("indexed-contended", false, IdCatchup::Contended);
    check_symbol_id_catchup("new-contended", true, IdCatchup::Contended);
}

#[test]
fn a_sync_that_writes_nothing_leaves_the_id_stale() {
    check_symbol_id_catchup("indexed-zero", false, IdCatchup::Zero);
    check_symbol_id_catchup("new-zero", true, IdCatchup::Zero);
}

#[test]
fn a_bare_call_has_no_sync_and_leaves_the_id_stale() {
    check_symbol_id_catchup("indexed-bare", false, IdCatchup::Bare);
    check_symbol_id_catchup("new-bare", true, IdCatchup::Bare);
}
