// codechi:test rit
use super::{python_factory_type, PythonTypeAnswer};
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};
use std::collections::BTreeSet;

mod integration {
    use super::*;
    fn fixture(definition: &str, signature: Option<&str>) -> (MemoryContext, ::shared::Node) {
        let mut ctx = MemoryContext::default();
        ctx.add_file("a.py", &format!("class C: pass\nclass D: pass\n{definition}\n"));
        let c = node("c", NodeKind::Class, "C", "C", "a.py", Language::Python, 1);
        let d = node("d", NodeKind::Class, "D", "D", "a.py", Language::Python, 2);
        let mut f = node("f", NodeKind::Function, "make", "make", "a.py", Language::Python, 3);
        f.end_line = 2 + u32::try_from(definition.lines().count()).unwrap();
        f.signature = signature.map(str::to_owned);
        ctx.add_node(c.clone()); ctx.add_node(d); ctx.add_node(f);
        (ctx, c)
    }

    // Fork name-matcher.ts:28587-28682.
    #[test]
    fn zit_factory_return_annotation_and_optional_annotation() {
        for annotation in ["() -> C", "() -> Optional[C]"] {
            let (ctx, c) = fixture("def make():\n    pass", Some(annotation));
            let mut read = BTreeSet::new();
            assert_eq!(python_factory_type("make", false, "a.py", &ctx, &mut read, 0), PythonTypeAnswer::Class(c));
            assert_eq!(read, BTreeSet::from(["a.py".into()]));
        }
    }

    #[test]
    fn zit_factory_return_arms_agree_or_disagree() {
        let (ctx, c) = fixture("def make():\n    if t: return C()\n    return C()", None);
        assert_eq!(python_factory_type("make", false, "a.py", &ctx, &mut BTreeSet::new(), 0), PythonTypeAnswer::Class(c));
        let (ctx, _) = fixture("def make():\n    if t: return C()\n    return D()", None);
        assert_eq!(python_factory_type("make", false, "a.py", &ctx, &mut BTreeSet::new(), 0), PythonTypeAnswer::Unknown);
    }

    #[test]
    fn zit_factory_generator_and_async_mismatch_are_unknown() {
        let (ctx, _) = fixture("def make():\n    yield C()\n    return C()", None);
        assert_eq!(python_factory_type("make", false, "a.py", &ctx, &mut BTreeSet::new(), 0), PythonTypeAnswer::Unknown);
        let (ctx, c) = fixture("async def make():\n    return C()", None);
        assert_eq!(python_factory_type("make", false, "a.py", &ctx, &mut BTreeSet::new(), 0), PythonTypeAnswer::Unknown);
        assert_eq!(python_factory_type("make", true, "a.py", &ctx, &mut BTreeSet::new(), 0), PythonTypeAnswer::Class(c));
    }

    #[test]
    fn zit_factory_depth_cap_is_three() {
        let (ctx, c) = fixture("def make():\n    return C()", None);
        assert_eq!(python_factory_type("make", false, "a.py", &ctx, &mut BTreeSet::new(), 3), PythonTypeAnswer::Class(c));
        assert_eq!(python_factory_type("make", false, "a.py", &ctx, &mut BTreeSet::new(), 4), PythonTypeAnswer::Unknown);
    }

    #[test]
    fn zit_factory_classmethod_cls_and_self_annotation() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("a.py", "class C:\n    @classmethod\n    def make(cls):\n        return cls()\n    @classmethod\n    def other(cls):\n        pass\n");
        let mut c = node("c", NodeKind::Class, "C", "C", "a.py", Language::Python, 1); c.end_line = 7;
        let mut make = node("m", NodeKind::Method, "make", "C::make", "a.py", Language::Python, 3); make.end_line = 4;
        let mut other = node("o", NodeKind::Method, "other", "C::other", "a.py", Language::Python, 6); other.end_line = 7; other.signature = Some("() -> Self".into());
        ctx.add_node(c.clone()); ctx.add_node(make); ctx.add_node(other);
        assert_eq!(python_factory_type("C.make", false, "a.py", &ctx, &mut BTreeSet::new(), 0), PythonTypeAnswer::Class(c.clone()));
        assert_eq!(python_factory_type("C.other", false, "a.py", &ctx, &mut BTreeSet::new(), 0), PythonTypeAnswer::Class(c));
    }
}
