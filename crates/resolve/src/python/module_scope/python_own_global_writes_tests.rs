// codechi:test rit
use super::python_own_global_writes;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

// Fork name-matcher.ts:1145-1163: None is ignored and constructor assignments give their type.
#[test]
fn zut_own_global_writes_constructor_and_none() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", "x = None\nx = C()\n");
    let global = node("x", NodeKind::Variable, "x", "x", "a.py", Language::Python, 1);
    let writes = python_own_global_writes(&global, &ctx).unwrap();
    assert_eq!(writes.len(), 1);
    assert_eq!(writes[0].r#type, "C");
    assert_eq!(writes[0].file, "a.py");
}

// Fork name-matcher.ts:1150-1160: an opaque assignment destroys the static type.
#[test]
fn zut_own_global_writes_opaque_assignment_is_unknown() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", "x = C()\nx = make()\n");
    let global = node("x", NodeKind::Variable, "x", "x", "a.py", Language::Python, 1);
    assert!(python_own_global_writes(&global, &ctx).is_none());
}

// Fork name-matcher.ts:1148: a write through `globals()` other than a literal-key read leaves the type unknown.
#[test]
fn zut_own_global_writes_namespace_write_is_unknown() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", "x = C()\nglobals().update(x=D())\n");
    let global = node("x", NodeKind::Variable, "x", "x", "a.py", Language::Python, 1);
    assert!(python_own_global_writes(&global, &ctx).is_none());
}

// Fork name-matcher.ts:1155-1158: an annotation is trusted over an opaque value; a constructor contradicting it
// leaves the type unknown.
#[test]
fn zut_own_global_writes_annotation_trusted_unless_contradicted() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("trusted.py", "x: Base = make()\n");
    ctx.add_file("contradicted.py", "x: A = B()\n");
    let trusted = node("x", NodeKind::Variable, "x", "x", "trusted.py", Language::Python, 1);
    let writes = python_own_global_writes(&trusted, &ctx).unwrap();
    assert_eq!(writes.iter().map(|w| w.r#type.as_str()).collect::<Vec<_>>(), vec!["Base"]);
    let contradicted = node("x", NodeKind::Variable, "x", "x", "contradicted.py", Language::Python, 1);
    assert!(python_own_global_writes(&contradicted, &ctx).is_none());
}
