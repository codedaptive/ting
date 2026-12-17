//! A Python `X().method` call through the resolver over hand-made nodes (the fork's `matchPythonFactoryChain`):
//! an imported class's method binds at 0.85, and a JavaScript reference of the same spelling does not bind.

pub(crate) mod integration {
use ::resolve_driver::ReferenceResolver;
    use resolve_context_memory::MemoryContext;
    use resolve_base_model::context::ResolutionContext;
    use ::resolve_base_model::test_support::uref;
    use shared_model::fixtures::node;
    use ::shared_model::{EdgeKind, Language, NodeKind};

    fn zit_python_factory_chain(
        language: Language,
        caller_file: &str,
        caller_source: &str,
        target_file: &str,
        target_source: &str,
        class: &str,
        call: &str,
        expected: Option<(&str, f64, Option<serde_json::Value>)>,
    ) {
        let mut ctx = MemoryContext::default();
        ctx.add_file(caller_file, caller_source);
        ctx.add_file(target_file, target_source);
        let mut caller = node("caller", NodeKind::Function, "test_call", "test_call", caller_file, language, 2);
        caller.end_line = 3;
        let mut class_node = node("class", NodeKind::Class, class, class, target_file, language, 1);
        class_node.end_line = 2;
        let qualified = format!("{class}::execute");
        let mut method = node("method", NodeKind::Method, "execute", &qualified, target_file, language, 2);
        method.end_line = 2;
        for n in [caller, class_node, method] { ctx.add_node(n); }
        let r = uref("caller", call, EdgeKind::Calls.into(), caller_file, language, 3);
        let got = ReferenceResolver::new(&ctx).resolve_one(&r).map(|hit| {
            let target = ctx.get_node_by_id(&hit.target_node_id).unwrap();
            let type_from = hit.metadata.and_then(|m| m.get("typeFrom").cloned());
            (target.qualified_name, hit.confidence, type_from)
        });
        assert_eq!(got, expected.map(|(target, confidence, type_from)| (target.to_owned(), confidence, type_from)), "{call}");
    }

    macro_rules! cases {
        ($( $case:ident: ($($args:expr),+ $(,)?) ),+ $(,)?) => {
        pub(crate) const ROWS: &[crate::Case] = &[
            $((stringify!($case), || { zit_python_factory_chain($($args),+); }),)+
        ];
    };
}

    cases! {
        zit_python_factory_chain_imported: (
            Language::Python,
            "tests/test_memory_adapter.py",
            "from moot_mgr.handler import MootMemoryHandler\ndef test_call():\n    MootMemoryHandler(base_url=url).execute(q)\n",
            "moot_mgr/handler.py",
            "class MootMemoryHandler:\n    def execute(self, q): pass\n",
            "MootMemoryHandler",
            "MootMemoryHandler().execute",
            Some(("MootMemoryHandler::execute", 0.85, None)),
        ),
        zit_python_factory_chain_javascript_decoy: (
            Language::Javascript,
            "tests/test_handler.js",
            "// caller\nfunction test_call() {\n    new Handler().execute();\n}\n",
            "handler.js",
            "class Handler {\n    execute() {}\n}\n",
            "Handler",
            "Handler().execute",
            None,
        ),
    }
}
