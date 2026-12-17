// codechi:test rit
use super::match_python_attr_call;
use crate::driver::go::GoMemo;
use crate::name_match::match_reference::match_reference;
use crate::name_match::ExactNameMemo;
use crate::rust::RustMemo;
use crate::swift::type_visibility::SwiftMemo;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::resolve_base::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use ::shared::{EdgeKind, Language, NodeKind};

mod integration {
    use super::*;

    fn add(ctx: &mut MemoryContext, file: &str, kind: NodeKind, name: &str, qualified: &str, start: u32, end: u32) {
        let mut n = node(qualified, kind, name, qualified, file, Language::Python, start);
        n.end_line = end;
        ctx.add_node(n);
    }

    fn reference(name: &str, file: &str, line: u32) -> UnresolvedRef {
        uref("caller", name, EdgeKind::Calls.into(), file, Language::Python, line)
    }

    fn resolve(ctx: &MemoryContext, r: &UnresolvedRef) -> Option<ResolvedRef> {
        match_reference(r, ctx, &SwiftMemo::default(), &RustMemo::default(), &ExactNameMemo::default(), &GoMemo::default(), &JsImportResolver::new())
    }

    fn edge(got: Option<ResolvedRef>, target: &str, confidence: f64) -> ResolvedRef {
        let got = got.expect("expected an instance-method edge");
        assert_eq!((got.target_node_id.as_str(), got.confidence, got.resolved_by), (target, confidence, ResolvedBy::InstanceMethod));
        got
    }

    fn basic(source: &str, call: &str, line: u32) -> (MemoryContext, UnresolvedRef) {
        let mut ctx = MemoryContext::default();
        ctx.add_file("use.py", source);
        (ctx, reference(call, "use.py", line))
    }

    fn handler(ctx: &mut MemoryContext, file: &str, class_line: u32, method_line: u32) {
        add(ctx, file, NodeKind::Class, "Handler", "Handler", class_line, method_line);
        add(ctx, file, NodeKind::Method, "execute", "Handler::execute", method_line, method_line);
    }

    #[test]
    fn zit_attr_call_self_constructor_and_same_file_metadata() {
        let (mut ctx, r) = basic("class Handler:\n    def execute(self): pass\nclass Owner:\n    def __init__(self):\n        self.h = Handler()\n    def run(self):\n        self.h.execute()\n", "self.h.execute", 7);
        handler(&mut ctx, "use.py", 1, 2);
        add(&mut ctx, "use.py", NodeKind::Class, "Owner", "Owner", 3, 7);
        let found = edge(resolve(&ctx, &r), "Handler::execute", 0.85);
        assert!(found.metadata.as_ref().and_then(|m| m.get("typeFrom")).is_none());
    }

    #[test]
    fn zit_attr_call_suffix_from_import() {
        let (mut ctx, r) = basic("from moot_memory import MootMemoryHandler\nclass Test:\n    def __init__(self):\n        self.h = MootMemoryHandler()\n    def run(self):\n        self.h.execute()\n", "self.h.execute", 6);
        ctx.add_file("app/moot_memory/moot_memory.py", "class MootMemoryHandler:\n    def execute(self): pass\n");
        add(&mut ctx, "use.py", NodeKind::Class, "Test", "Test", 2, 6);
        add(&mut ctx, "app/moot_memory/moot_memory.py", NodeKind::Class, "MootMemoryHandler", "MootMemoryHandler", 1, 2);
        add(&mut ctx, "app/moot_memory/moot_memory.py", NodeKind::Method, "execute", "MootMemoryHandler::execute", 2, 2);
        edge(resolve(&ctx, &r), "MootMemoryHandler::execute", 0.85);
    }

    #[test]
    fn zit_attr_call_relative_import_write_not_builtin_dropped() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("queuekit/queue.py", "from .filesystem_backend import FilesystemBackend\nclass Queue:\n    def __init__(self):\n        self.backend = FilesystemBackend()\n    def run(self):\n        self.backend.write(x)\n");
        ctx.add_file("queuekit/filesystem_backend.py", "class FilesystemBackend:\n    def write(self, x): pass\n");
        add(&mut ctx, "queuekit/queue.py", NodeKind::Class, "Queue", "Queue", 2, 6);
        add(&mut ctx, "queuekit/filesystem_backend.py", NodeKind::Class, "FilesystemBackend", "FilesystemBackend", 1, 2);
        add(&mut ctx, "queuekit/filesystem_backend.py", NodeKind::Method, "write", "FilesystemBackend::write", 2, 2);
        edge(resolve(&ctx, &reference("self.backend.write", "queuekit/queue.py", 6)), "FilesystemBackend::write", 0.85);
    }

    #[test]
    fn zit_attr_call_innermost_nested_class() {
        let (mut ctx, r) = basic("class Handler:\n    def execute(self): pass\nclass Outer:\n    class Inner:\n        def __init__(self):\n            self.h = Handler()\n        def run(self):\n            self.h.execute()\n", "self.h.execute", 8);
        handler(&mut ctx, "use.py", 1, 2);
        add(&mut ctx, "use.py", NodeKind::Class, "Outer", "Outer", 3, 8);
        add(&mut ctx, "use.py", NodeKind::Class, "Inner", "Outer::Inner", 4, 8);
        edge(resolve(&ctx, &r), "Handler::execute", 0.85);
    }

    #[test]
    fn zit_attr_call_inherited_method() {
        let (mut ctx, r) = basic("class Base:\n    def execute(self): pass\nclass Handler(Base): pass\nclass Owner:\n    h: Handler\n    def run(self):\n        self.h.execute()\n", "self.h.execute", 7);
        add(&mut ctx, "use.py", NodeKind::Class, "Base", "Base", 1, 2);
        add(&mut ctx, "use.py", NodeKind::Method, "execute", "Base::execute", 2, 2);
        add(&mut ctx, "use.py", NodeKind::Class, "Handler", "Handler", 3, 3);
        add(&mut ctx, "use.py", NodeKind::Class, "Owner", "Owner", 4, 7);
        edge(resolve(&ctx, &r), "Base::execute", 0.8);
    }

    #[test]
    fn zit_attr_call_unique_subclass_method() {
        let (mut ctx, r) = basic("class Base: pass\nclass Child(Base):\n    def execute(self): pass\nclass Owner:\n    h: Base\n    def run(self):\n        self.h.execute()\n", "self.h.execute", 7);
        add(&mut ctx, "use.py", NodeKind::Class, "Base", "Base", 1, 1);
        add(&mut ctx, "use.py", NodeKind::Class, "Child", "Child", 2, 3);
        add(&mut ctx, "use.py", NodeKind::Method, "execute", "Child::execute", 3, 3);
        add(&mut ctx, "use.py", NodeKind::Class, "Owner", "Owner", 4, 7);
        edge(resolve(&ctx, &r), "Child::execute", 0.8);
    }

    #[test]
    fn zit_attr_call_runtime_list_is_authoritative_no_edge() {
        let (mut ctx, r) = basic("class Owner:\n    def __init__(self):\n        self.data = []\n    def run(self):\n        self.data.append(x)\n", "self.data.append", 5);
        add(&mut ctx, "use.py", NodeKind::Class, "Owner", "Owner", 1, 5);
        assert_eq!(match_python_attr_call("self.data", "append", &r, &ctx, &|_: &str| None), Some(None));
        assert!(resolve(&ctx, &r).is_none());
    }

    #[test]
    fn zit_attr_call_outside_class_value_is_runtime() {
        let (mut ctx, r) = basic("import requests\nclass Owner:\n    def __init__(self):\n        self.s = requests.Session()\n    def run(self):\n        self.s.get()\n", "self.s.get", 6);
        add(&mut ctx, "use.py", NodeKind::Class, "Owner", "Owner", 2, 6);
        assert_eq!(match_python_attr_call("self.s", "get", &r, &ctx, &|_: &str| None), Some(None));
        assert!(resolve(&ctx, &r).is_none());
    }

    #[test]
    fn zit_attr_call_absent_attribute_and_deep_chain_stay_open() {
        let (mut ctx, r) = basic("class Owner:\n    def run(self):\n        self.a.b.m()\n", "self.a.b.m", 3);
        add(&mut ctx, "use.py", NodeKind::Class, "Owner", "Owner", 1, 3);
        assert_eq!(match_python_attr_call("self.a", "m", &r, &ctx, &|_: &str| None), None);
        assert_eq!(match_python_attr_call("self.a.b", "m", &r, &ctx, &|_: &str| None), None);
    }

    #[test]
    fn zit_attr_call_deep_chain_does_not_use_typed_first_attribute() {
        let (mut ctx, r) = basic("class Handler:\n    def execute(self): pass\nclass Owner:\n    def __init__(self):\n        self.h = Handler()\n    def run(self):\n        self.h.x.execute()\n", "self.h.x.execute", 7);
        handler(&mut ctx, "use.py", 1, 2);
        add(&mut ctx, "use.py", NodeKind::Class, "Owner", "Owner", 3, 7);
        edge(match_python_attr_call("self.h", "execute", &r, &ctx, &|_: &str| None).flatten(), "Handler::execute", 0.85);
        assert_eq!(match_python_attr_call("self.h.x", "execute", &r, &ctx, &|_: &str| None), None);
    }

    #[test]
    fn zit_attr_call_project_namespace_alone_stops_fallback() {
        let (mut ctx, r) = basic("import utils\ndef run():\n    utils.x.y()\n", "utils.x.y", 3);
        ctx.add_file("utils.py", "x = 1\n");
        assert!(!crate::python::module_scope::is_python_outside_module_receiver("utils", &r, &ctx));
        assert_eq!(match_python_attr_call("utils.x", "y", &r, &ctx, &|_: &str| None), Some(None));
    }

    #[test]
    fn zit_attr_call_classmethod_cls_and_capitalized_head() {
        let (mut ctx, r) = basic("class Handler:\n    def execute(self): pass\nclass Svc:\n    registry: Handler\n    @classmethod\n    def run(cls):\n        cls.registry.execute()\n", "cls.registry.execute", 7);
        handler(&mut ctx, "use.py", 1, 2);
        add(&mut ctx, "use.py", NodeKind::Class, "Svc", "Svc", 3, 7);
        edge(resolve(&ctx, &r), "Handler::execute", 0.85);
        edge(resolve(&ctx, &reference("Svc.registry.execute", "use.py", 7)), "Handler::execute", 0.85);
    }

    #[test]
    fn zit_attr_call_local_annotated_head() {
        let (mut ctx, r) = basic("class Handler:\n    def execute(self): pass\nclass Config:\n    client: Handler\ndef run():\n    cfg: Config = make()\n    cfg.client.execute()\n", "cfg.client.execute", 7);
        handler(&mut ctx, "use.py", 1, 2);
        add(&mut ctx, "use.py", NodeKind::Class, "Config", "Config", 3, 4);
        add(&mut ctx, "use.py", NodeKind::Function, "run", "caller", 5, 7);
        edge(resolve(&ctx, &r), "Handler::execute", 0.85);
    }

    #[test]
    fn zit_attr_call_outside_and_project_namespace_roots_stop_fallback() {
        let (mut ctx, r) = basic("import os\nimport utils\ndef run():\n    os.path.exists()\n    utils.x.y()\n", "os.path.exists", 4);
        ctx.add_file("utils.py", "x = 1\n");
        assert_eq!(match_python_attr_call("os.path", "exists", &r, &ctx, &|_: &str| None), Some(None));
        let project = reference("utils.x.y", "use.py", 5);
        assert_eq!(match_python_attr_call("utils.x", "y", &project, &ctx, &|_: &str| None), Some(None));
    }

    #[test]
    fn zit_attr_call_outside_base_supplies_runtime() {
        let (mut ctx, r) = basic("import unittest\nclass T(unittest.TestCase):\n    def run(self):\n        self.client.get()\n", "self.client.get", 4);
        add(&mut ctx, "use.py", NodeKind::Class, "T", "T", 2, 4);
        assert_eq!(match_python_attr_call("self.client", "get", &r, &ctx, &|_: &str| None), Some(None));
    }

    #[test]
    fn zit_attr_call_missing_method_known_and_unknown_hierarchy() {
        for (base, expected) in [("", Some(None)), ("(Missing)", None)] {
            let (mut ctx, r) = basic(&format!("class Handler{base}: pass\nclass Owner:\n    h: Handler\n    def run(self):\n        self.h.execute()\n"), "self.h.execute", 5);
            add(&mut ctx, "use.py", NodeKind::Class, "Handler", "Handler", 1, 1);
            add(&mut ctx, "use.py", NodeKind::Class, "Owner", "Owner", 2, 5);
            assert_eq!(match_python_attr_call("self.h", "execute", &r, &ctx, &|_: &str| None), expected);
        }
    }

    #[test]
    fn zit_attr_call_builtin_first_segment_filter_blocks_real_candidate() {
        let (mut ctx, r) = basic("class Handler:\n    def execute(self): pass\nclass Holder:\n    h: Handler\ndef run():\n    list = Holder()\n    list.h.execute()\n", "list.h.execute", 7);
        handler(&mut ctx, "use.py", 1, 2);
        add(&mut ctx, "use.py", NodeKind::Class, "Holder", "Holder", 3, 4);
        add(&mut ctx, "use.py", NodeKind::Function, "run", "caller", 5, 7);
        edge(match_python_attr_call("list.h", "execute", &r, &ctx, &|h: &str| (h == "list").then(|| "Holder".to_owned())).flatten(), "Handler::execute", 0.85);
        assert!(resolve(&ctx, &r).is_none());
    }

    #[test]
    fn zit_attr_call_type_from_other_file() {
        let (mut ctx, r) = basic("from config import Config\ndef run():\n    cfg: Config = make()\n    cfg.client.execute()\n", "cfg.client.execute", 4);
        ctx.add_file("config.py", "class Handler:\n    def execute(self): pass\nclass Config:\n    client: Handler\n");
        handler(&mut ctx, "config.py", 1, 2);
        add(&mut ctx, "config.py", NodeKind::Class, "Config", "Config", 3, 4);
        add(&mut ctx, "use.py", NodeKind::Function, "run", "caller", 2, 4);
        let found = edge(resolve(&ctx, &r), "Handler::execute", 0.85);
        assert_eq!(found.metadata.as_ref().and_then(|m| m.get("typeFrom")), Some(&serde_json::json!(["config.py"])));
    }
}
