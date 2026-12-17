// codechi:test zut
//! `ExtractionResult` starts empty and not marked as read by the fallback walker.

use super::ExtractionResult;

#[test]
fn the_default_result_has_nothing_in_it() {
    let result = ExtractionResult::default();
    assert!(result.nodes.is_empty() && result.edges.is_empty());
    assert!(result.unresolved_references.is_empty() && result.errors.is_empty());
    assert_eq!(result.duration_ms, 0.0);
    assert!(!result.fallback_only);
}
