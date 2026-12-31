// codechi:test rit
use super::{python_evidence_class, PythonEvidence, PythonTypeAnswer};
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};
use std::collections::BTreeSet;

mod integration {
    use super::*;
    // Fork name-matcher.ts:28553-28575.
    #[test]
    fn zit_evidence_external_type_is_runtime_except_class_level() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("a.py", "import requests\n");
        let evidence = |class_level| PythonEvidence::Type { name: "requests.Session".into(), class_level };
        assert_eq!(python_evidence_class(&evidence(false), "a.py", &ctx, &mut BTreeSet::new(), 0, None), PythonTypeAnswer::Runtime);
        assert_eq!(python_evidence_class(&evidence(true), "a.py", &ctx, &mut BTreeSet::new(), 0, None), PythonTypeAnswer::Unknown);
    }

    #[test]
    fn zit_evidence_cls_factory_needs_receiver_and_no_await() {
        let ctx = MemoryContext::default();
        let cls = node("c", NodeKind::Class, "C", "C", "a.py", Language::Python, 1);
        let cls_call = PythonEvidence::Factory { callee: "cls".into(), awaited: false };
        let awaited = PythonEvidence::Factory { callee: "cls".into(), awaited: true };
        assert_eq!(python_evidence_class(&cls_call, "a.py", &ctx, &mut BTreeSet::new(), 0, Some(&cls)), PythonTypeAnswer::Class(cls.clone()));
        assert_eq!(python_evidence_class(&cls_call, "a.py", &ctx, &mut BTreeSet::new(), 0, None), PythonTypeAnswer::Unknown);
        assert_eq!(python_evidence_class(&awaited, "a.py", &ctx, &mut BTreeSet::new(), 0, Some(&cls)), PythonTypeAnswer::Unknown);
    }

    #[test]
    fn zit_evidence_arms_must_agree() {
        let ctx = MemoryContext::default();
        let both = PythonEvidence::Arms(Box::new(PythonEvidence::Runtime), Box::new(PythonEvidence::Runtime));
        assert_eq!(python_evidence_class(&both, "a.py", &ctx, &mut BTreeSet::new(), 0, None), PythonTypeAnswer::Runtime);
    }
}
