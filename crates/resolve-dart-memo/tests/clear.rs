use resolve_dart_memo::DartMemo;

#[test]
fn clear_resets_library_bindings_and_chain_evidence() {
    let memo = DartMemo::default();
    memo.libraries.lock().unwrap().directives.insert("missing".into(), None);
    memo.local_scopes.lock().unwrap().insert("file".into(), Some(Default::default()));
    memo.chain.lock().unwrap().getters.insert("member".into(), true);
    memo.clear();
    memo.clear();
    assert!(memo.libraries.lock().unwrap().directives.is_empty());
    assert!(memo.local_scopes.lock().unwrap().is_empty());
    assert!(memo.chain.lock().unwrap().getters.is_empty());
}
