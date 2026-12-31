// codechi:test rit
use super::{python_agree, PythonTypeAnswer};
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

// Fork name-matcher.ts:28541-28545.
#[test]
fn zut_agree_requires_nonempty_identical_non_unknown_answers() {
    let a = PythonTypeAnswer::Class(node("a", NodeKind::Class, "A", "A", "a.py", Language::Python, 1));
    let b = PythonTypeAnswer::Class(node("b", NodeKind::Class, "B", "B", "a.py", Language::Python, 2));
    assert_eq!(python_agree(&[]), PythonTypeAnswer::Unknown);
    assert_eq!(python_agree(&[a.clone(), a.clone()]), a.clone());
    assert_eq!(python_agree(&[PythonTypeAnswer::Runtime, PythonTypeAnswer::Runtime]), PythonTypeAnswer::Runtime);
    assert_eq!(python_agree(&[a.clone(), b]), PythonTypeAnswer::Unknown);
    assert_eq!(python_agree(&[a.clone(), PythonTypeAnswer::Runtime]), PythonTypeAnswer::Unknown);
    assert_eq!(python_agree(&[a, PythonTypeAnswer::Unknown]), PythonTypeAnswer::Unknown);
}
