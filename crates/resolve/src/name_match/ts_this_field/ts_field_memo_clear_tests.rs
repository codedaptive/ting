// codechi:test rit
//! `TsFieldMemo::clear` forgets every class's lines, declaration and named class.

use super::ts_field_memo::TsFieldMemo;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};
use std::sync::Arc;

#[test]
fn zut_a_cleared_ts_field_memo_holds_nothing() {
    let memo = TsFieldMemo::default();
    let lines: Arc<[String]> = Arc::from(vec!["class A {}".to_owned()]);
    memo.class_lines.lock().unwrap().push_back((("a.ts".into(), 1, 1), lines));
    memo.declarations.lock().unwrap().insert(("a".into(), "next".into()), None);
    let base = node("b", NodeKind::Class, "B", "B", "a.ts", Language::Typescript, 1);
    memo.named_classes.lock().unwrap().insert(("a.ts".into(), Language::Typescript, "B".into()), Some(base));
    memo.clear();
    assert!(memo.class_lines.lock().unwrap().is_empty());
    assert!(memo.declarations.lock().unwrap().is_empty());
    assert!(memo.named_classes.lock().unwrap().is_empty());
}
