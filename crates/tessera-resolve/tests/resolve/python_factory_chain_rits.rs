//! Python/JS source discovery and extraction -> index/resolve -> Store: factory-chain interface outcomes.

use crate::promoted_rits::fixture;

use ::shared_model::{Edge, EdgeKind, Node, NodeKind, ReferenceKind};
use fixture::Indexed;

fn method(index: &Indexed, file: &str, name: &str, qualified: &str) -> Node {
    let target = index.named(file, name);
    assert_eq!(target.kind, NodeKind::Method);
    assert_eq!(target.qualified_name, qualified);
    target
}

fn chain_calls(index: &Indexed, file: &str, chain: &str) -> Vec<Edge> {
    let caller = index.named(file, "invoke");
    assert_eq!(caller.kind, NodeKind::Function);
    index
        .store
        .edges_out(&caller.id, &[EdgeKind::Calls])
        .unwrap()
        .into_iter()
        .filter(|edge| {
            edge.metadata
                .as_ref()
                .is_some_and(|metadata| metadata["refName"] == chain)
        })
        .collect()
}

fn assert_call(
    index: &Indexed,
    chain: &str,
    target: &Node,
    confidence: f64,
    type_from: Option<serde_json::Value>,
) {
    let calls = chain_calls(index, "use.py", chain);
    assert_eq!(calls.len(), 1, "one persisted outer chain {chain}: {calls:?}");
    assert_eq!(calls[0].target, target.id);
    let metadata = calls[0].metadata.as_ref().unwrap();
    assert_eq!(metadata["resolvedBy"], "instance-method");
    assert_eq!(metadata["confidence"], confidence);
    assert_eq!(metadata.get("typeFrom"), type_from.as_ref());
}

fn assert_unlinked(index: &Indexed, file: &str, chain: &str, candidate: &Node) {
    let caller = index.named(file, "invoke");
    let references = index
        .store
        .references_from_nodes(&[&caller.id], &[ReferenceKind::Edge(EdgeKind::Calls)])
        .unwrap();
    assert!(
        references.iter().any(|reference| reference.reference_name == chain),
        "actual extracted outer reference {chain}: {references:?}"
    );
    let calls = index.store.edges_out(&caller.id, &[EdgeKind::Calls]).unwrap();
    assert!(
        calls.iter().all(|edge| edge.target != candidate.id),
        "the project method is not a fallback: {calls:?}"
    );
    assert!(chain_calls(index, file, chain).is_empty(), "{calls:?}");
}

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_python_factory_chain_imported_class_has_no_type_from", || {
        let index = Indexed::new("python-factory-import-15807", &[
            ("moot_mgr/__init__.py", ""),
            ("moot_mgr/handler.py", "class MootMemoryHandler:\n    def execute(self, query):\n        pass\n"),
            ("use.py", "from moot_mgr.handler import MootMemoryHandler\n\ndef invoke():\n    MootMemoryHandler(base_url='http://example.invalid').execute('query')\n"),
        ]);
        let target = method(&index, "moot_mgr/handler.py", "execute", "MootMemoryHandler::execute");
        assert_call(&index, "MootMemoryHandler().execute", &target, 0.85, None);
    }),
    ("rit_python_factory_chain_inherited_method_tracks_foreign_class_file", || {
        let index = Indexed::new("python-factory-base-15807", &[
            ("classes.py", "class Base:\n    def run(self):\n        pass\n\nclass Child(Base):\n    pass\n"),
            ("use.py", "from classes import Child\n\ndef invoke():\n    Child().run()\n"),
        ]);
        let child = index.named("classes.py", "Child");
        let base = index.named("classes.py", "Base");
        assert_eq!((child.kind, base.kind), (NodeKind::Class, NodeKind::Class));
        let bases = index.store.edges_out(&child.id, &[EdgeKind::Extends]).unwrap();
        assert!(bases.iter().any(|edge| edge.target == base.id), "{bases:?}");
        let target = method(&index, "classes.py", "run", "Base::run");
        assert_call(&index, "Child().run", &target, 0.8, Some(serde_json::json!(["classes.py"])));
    }),
    ("rit_python_factory_chain_typed_factory_tracks_foreign_factory_file", || {
        let index = Indexed::new("python-factory-return-15807", &[
            ("factory.py", "class Client:\n    def send(self):\n        pass\n\ndef make_client() -> Client:\n    return Client()\n"),
            ("use.py", "from factory import make_client\n\ndef invoke():\n    make_client().send()\n"),
        ]);
        let factory = index.named("factory.py", "make_client");
        assert_eq!(factory.kind, NodeKind::Function);
        assert!(factory.signature.as_deref().unwrap().contains("-> Client"));
        let target = method(&index, "factory.py", "send", "Client::send");
        assert_call(&index, "make_client().send", &target, 0.85, Some(serde_json::json!(["factory.py"])));
    }),
    ("rit_python_factory_chain_lowercase_class_is_not_a_factory", || {
        let index = Indexed::new("python-factory-lowercase-15807", &[
            ("use.py", "class handler:\n    def execute(self):\n        pass\n\ndef invoke():\n    handler().execute()\n"),
        ]);
        assert_eq!(index.named("use.py", "handler").kind, NodeKind::Class);
        let candidate = method(&index, "use.py", "execute", "handler::execute");
        assert_unlinked(&index, "use.py", "handler().execute", &candidate);
    }),
    ("rit_python_factory_chain_builtin_method_is_not_linked", || {
        let index = Indexed::new("python-factory-builtin-15807", &[
            ("use.py", "class Handler:\n    def get(self):\n        pass\n\ndef invoke():\n    Handler().get()\n"),
        ]);
        assert_eq!(index.named("use.py", "Handler").kind, NodeKind::Class);
        let candidate = method(&index, "use.py", "get", "Handler::get");
        assert_unlinked(&index, "use.py", "Handler().get", &candidate);
    }),
    ("rit_python_factory_chain_parameter_rebinding_does_not_use_module_class", || {
        let index = Indexed::new("python-factory-rebound-15807", &[
            ("use.py", "class Handler:\n    def execute(self):\n        pass\n\ndef invoke(Handler):\n    Handler().execute()\n"),
        ]);
        assert_eq!(index.named("use.py", "Handler").kind, NodeKind::Class);
        let caller = index.named("use.py", "invoke");
        assert!(caller.signature.as_deref().unwrap().contains("(Handler)"));
        let candidate = method(&index, "use.py", "execute", "Handler::execute");
        assert_unlinked(&index, "use.py", "Handler().execute", &candidate);
    }),
    ("rit_python_factory_chain_javascript_does_not_use_python_rule", || {
        let index = Indexed::new("python-factory-js-15807", &[
            ("use.js", "class Handler {\n    execute() {}\n}\n\nfunction invoke() {\n    Handler().execute();\n}\n"),
        ]);
        assert_eq!(index.named("use.js", "Handler").kind, NodeKind::Class);
        let candidate = method(&index, "use.js", "execute", "Handler::execute");
        assert_unlinked(&index, "use.js", "Handler().execute", &candidate);
    }),
];
