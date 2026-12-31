// codechi:test rit
use super::{python_attr_statements, PythonEvidence};
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

mod integration {
    use super::*;
    fn owner(text: &str) -> (MemoryContext, ::shared::Node) {
        let mut ctx = MemoryContext::default();
        ctx.add_file("a.py", text);
        let mut c = node("owner", NodeKind::Class, "Owner", "Owner", "a.py", Language::Python, 1);
        c.end_line = text.lines().count().try_into().unwrap();
        ctx.add_node(c.clone());
        (ctx, c)
    }
    fn typed(name: &str, class_level: bool) -> PythonEvidence {
        PythonEvidence::Type { name: name.into(), class_level }
    }

    #[test]
    fn zit_pin_class_attr_escapes_names_and_cache_keys() {
        let (ctx, c) = owner("class Owner:\n    axb = Wrong()\n    a.b = Right()\n    other = Second()\n");
        assert_eq!(python_attr_statements(&c, "a.b", &ctx), (true, vec![typed("Right", true)]));
        assert_eq!(python_attr_statements(&c, "other", &ctx), (true, vec![typed("Second", true)]));
    }

    #[test]
    fn zit_pin_self_attr_ascii_boundary_escaping_and_cache_keys() {
        let (ctx, c) = owner("class Owner:\n    def f(self):\n        self.axb = Wrong()\n        notself.a.b = Wrong()\n        éself.a.b = Right()\n        self.other = Second()\n");
        assert_eq!(python_attr_statements(&c, "a.b", &ctx), (true, vec![typed("Right", false)]));
        assert_eq!(python_attr_statements(&c, "other", &ctx), (true, vec![typed("Second", false)]));
    }

    // Fork name-matcher.ts:28248-28338.
    #[test]
    fn zit_attr_statements_class_level_self_cls_and_annotations() {
        let (ctx, c) = owner("class Owner:\n    item = Client()\n    def f(self):\n        self.item: Client\n        cls.item = Client()\n");
        assert_eq!(python_attr_statements(&c, "item", &ctx), (true, vec![typed("Client", true), typed("Client", false), typed("Client", false)]));
    }

    #[test]
    fn zit_attr_statements_untyped_mention_shadows() {
        let (ctx, c) = owner("class Owner:\n    def f(self):\n        self.item = unknown\n");
        assert_eq!(python_attr_statements(&c, "item", &ctx), (true, vec![]));
        assert_eq!(python_attr_statements(&c, "other", &ctx), (false, vec![]));
    }

    #[test]
    fn zit_attr_statements_nested_class_and_docstring_not_evidence() {
        let (mut ctx, c) = owner("class Owner:\n    \"\"\"self.item = Fake()\"\"\"\n    class Inner:\n        item = Fake()\n");
        let mut inner = node("inner", NodeKind::Class, "Inner", "Owner::Inner", "a.py", Language::Python, 3);
        inner.end_line = 4;
        ctx.add_node(inner);
        assert_eq!(python_attr_statements(&c, "item", &ctx), (false, vec![]));
    }

    #[test]
    fn zit_attr_statements_callback_and_rebinding_are_mentions_not_evidence() {
        let (ctx, c) = owner("class Owner:\n    def f(self):\n        Client = load()\n        self.item = Client()\n        def callback():\n            self.item = Other()\n");
        assert_eq!(python_attr_statements(&c, "item", &ctx), (true, vec![]));
    }

    #[test]
    fn zit_attr_statements_parameter_type_and_multiline_value() {
        let (ctx, c) = owner("class Owner:\n    def f(self, cap: Capture):\n        self.cap = cap\n        self.item = Client(\n            cap)\n");
        assert_eq!(python_attr_statements(&c, "cap", &ctx), (true, vec![typed("Capture", false)]));
        assert_eq!(python_attr_statements(&c, "item", &ctx), (true, vec![typed("Client", false)]));
    }

    #[test]
    fn zit_attr_statements_unreadable_file_not_mentioned() {
        let c = node("c", NodeKind::Class, "Owner", "Owner", "missing.py", Language::Python, 1);
        assert_eq!(python_attr_statements(&c, "item", &MemoryContext::default()), (false, vec![]));
    }
}
