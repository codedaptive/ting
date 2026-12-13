use resolve_type_memo::{ReExports, SwiftMemo};
use std::sync::Arc;

#[test]
fn clear_forgets_both_graph_generations_and_module_evidence() {
    let mut memo = SwiftMemo::default();
    assert!(memo.supertypes.get("Go Child").is_none());
    memo.supertypes.put("Go Child".into(), (7, vec!["Parent".into()]));
    memo.extension.put("A".into(), true);
    *memo.re_exports.lock().unwrap() = Some(Arc::new(ReExports::default()));
    memo.clear();
    assert!(memo.supertypes.get("Go Child").is_none());
    assert!(memo.extension.get("A").is_none());
    assert!(memo.re_exports.lock().unwrap().is_none());
    memo.clear();
    assert!(memo.supertypes.get("Go Child").is_none());
}

#[test]
fn field_clear_keeps_only_the_position_probe_counter() {
    use std::sync::atomic::Ordering;
    let memo = resolve_type_memo::TsFieldMemo::default();
    memo.position_probes.store(8, Ordering::Relaxed);
    memo.declarations.lock().unwrap().insert(("C".into(), "name".into()), None);
    memo.class_lines.lock().unwrap().push_back((("file".into(), 1, 4), Arc::from([])));
    memo.named_classes.lock().unwrap().insert(("file".into(), shared_model::Language::Tsx, "C".into()), None);
    memo.clear();
    assert!(memo.class_lines.lock().unwrap().is_empty());
    assert!(memo.declarations.lock().unwrap().is_empty());
    assert!(memo.named_classes.lock().unwrap().is_empty());
    assert_eq!(memo.position_probes.load(Ordering::Relaxed), 8);
}

#[test]
fn ruby_clear_drops_all_four_indexes() {
    let memo = resolve_type_memo::RubyMemo::default();
    memo.mixins.lock().unwrap().insert("A".into(), Arc::default());
    memo.ancestry.lock().unwrap().insert(("A".into(), true), Arc::from(["B".into()]));
    memo.method_owners.lock().unwrap().insert("run".into(), Arc::default());
    memo.file_scopes.lock().unwrap().insert("file".into(), Arc::from([]));
    memo.clear();
    memo.clear();
    assert!(memo.mixins.lock().unwrap().is_empty());
    assert!(memo.ancestry.lock().unwrap().is_empty());
    assert!(memo.method_owners.lock().unwrap().is_empty());
    assert!(memo.file_scopes.lock().unwrap().is_empty());
}
