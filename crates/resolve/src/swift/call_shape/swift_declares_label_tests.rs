// codechi:test rit
use super::swift_declares_label::swift_declares_label;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::NodeKind;

mod integration {
    use super::*;

    #[test]
    fn zit_regex_once_method_and_label_patterns_are_distinct_and_escaped() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("A.swift", "func makeX(custom: Int) {} func make(customX: Int) {}\nfunc aXb(label: Int) {}\nfunc a.b(\n customé: Int) {}\nfunc second(other: Int) {}\n");
        let make = node("1", NodeKind::Method, "make", "make", "A.swift", Language::Swift, 1);
        let dotted = node("2", NodeKind::Method, "a.b", "a.b", "A.swift", Language::Swift, 2);
        let second = node("3", NodeKind::Method, "second", "second", "A.swift", Language::Swift, 5);
        assert!(!swift_declares_label(&make, "custom", &ctx));
        assert!(swift_declares_label(&dotted, "custom", &ctx));
        assert!(!swift_declares_label(&dotted, "label", &ctx));
        assert!(swift_declares_label(&second, "other", &ctx));
    }

    #[test]
    fn zit_a_project_label_identifies_the_method_and_a_std_label_does_not() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("A.swift", "extension W {\n    func contains(jpeg marker: Int) -> Bool { false }\n    func index(of x: Int) {}\n}\n");
        let contains = node(
            "1",
            NodeKind::Method,
            "contains",
            "W::contains",
            "A.swift",
            Language::Swift,
            2,
        );
        let index = node(
            "2",
            NodeKind::Method,
            "index",
            "W::index",
            "A.swift",
            Language::Swift,
            3,
        );
        assert!(swift_declares_label(&contains, "jpeg", &ctx));
        assert!(!swift_declares_label(&contains, "png", &ctx));
        assert!(!swift_declares_label(&contains, "", &ctx));
        assert!(!swift_declares_label(&index, "of", &ctx));
    }
}
