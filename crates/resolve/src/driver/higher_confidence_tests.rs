// codechi:test rit
//! The driver's strict-greater, first-on-tie candidate comparison.

use super::higher_confidence::higher_confidence;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::ResolvedBy;
use ::resolve_base::types::ResolvedRef;
use ::shared::EdgeKind;
use ::shared::Language;

fn candidate(id: &str, confidence: f64) -> ResolvedRef {
    ResolvedRef::new(
        &uref(
            "caller",
            "call",
            EdgeKind::Calls.into(),
            "src/lib.rs",
            Language::Rust,
            1,
        ),
        id,
        confidence,
        ResolvedBy::Import,
    )
}

#[test]
fn u3_higher_confidence_keeps_absence_and_the_only_candidate() {
    assert_eq!(higher_confidence(None, None), None);
    let only = candidate("only", 0.5);
    assert_eq!(
        higher_confidence(Some(only.clone()), None),
        Some(only.clone())
    );
    assert_eq!(higher_confidence(None, Some(only.clone())), Some(only));
}

#[test]
fn u3_higher_confidence_uses_strict_greater_and_preserves_the_first_on_a_tie() {
    let first = candidate("first", 0.7);
    assert_eq!(
        higher_confidence(Some(first.clone()), Some(candidate("lower", 0.5))),
        Some(first.clone())
    );
    assert_eq!(
        higher_confidence(Some(first.clone()), Some(candidate("tie", 0.7))),
        Some(first.clone())
    );
    assert_eq!(
        higher_confidence(Some(first), Some(candidate("higher", 0.9))),
        Some(candidate("higher", 0.9))
    );
}
