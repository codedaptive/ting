// codechi:test zit
//! Clearing the memo.

use super::declared_parameters::DeclaredParameters;
use super::type_parameter_memo::TypeParameterMemo;
use std::sync::Arc;

#[test]
fn clear_empties_it() {
    let memo = TypeParameterMemo::default();
    memo.declared
        .lock()
        .unwrap()
        .insert("n".into(), Arc::new(DeclaredParameters::new()));
    memo.clear();
    assert!(memo.declared.lock().unwrap().is_empty());
}
