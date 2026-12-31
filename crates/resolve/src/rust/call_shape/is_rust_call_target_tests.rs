// codechi:test rit
//! Shared Rust candidates are filtered by call shape before ranking, not after choosing a namesake.

use super::{is_rust_call_target, RustCallShapeKind};
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::NodeKind;

#[test]
fn u3_bare_and_chained_shapes_separate_methods_from_free_functions() {
    let method = node(
        "m",
        NodeKind::Method,
        "short",
        "Arg::short",
        "src/lib.rs",
        Language::Rust,
        1,
    );
    let function = node(
        "f",
        NodeKind::Function,
        "short",
        "short",
        "src/lib.rs",
        Language::Rust,
        1,
    );
    assert!(!is_rust_call_target(
        &method,
        Some(&RustCallShapeKind::Bare),
        false
    ));
    assert!(is_rust_call_target(
        &function,
        Some(&RustCallShapeKind::Bare),
        false
    ));
    assert!(is_rust_call_target(
        &method,
        Some(&RustCallShapeKind::Chained("flag".into())),
        false
    ));
    assert!(!is_rust_call_target(
        &function,
        Some(&RustCallShapeKind::Chained("flag".into())),
        false
    ));
    assert!(is_rust_call_target(&method, None, false));
    assert!(is_rust_call_target(
        &method,
        Some(&RustCallShapeKind::Path),
        false
    ));
}

#[test]
fn u3_std_named_methods_require_owner_evidence_and_tuples_never_supply_it() {
    let method = node(
        "m",
        NodeKind::Method,
        "len",
        "Pool::len",
        "src/lib.rs",
        Language::Rust,
        1,
    );
    for receiver in ["self", "Self", "pool", "make_pool"] {
        assert!(
            is_rust_call_target(
                &method,
                Some(&RustCallShapeKind::Chained(receiver.into())),
                true
            ),
            "{receiver}"
        );
    }
    for receiver in ["", "list", "()"] {
        assert!(
            !is_rust_call_target(
                &method,
                Some(&RustCallShapeKind::Chained(receiver.into())),
                true
            ),
            "{receiver}"
        );
    }
}
