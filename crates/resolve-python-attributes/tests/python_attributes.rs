use ::resolve_context_memory::MemoryContext;
use ::resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use ::resolve_base_model::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use ::shared_model::{EdgeKind, Language, NodeKind};
use resolve_python_attributes::match_python_attr_call;

fn add(ctx: &mut MemoryContext, file: &str, kind: NodeKind, name: &str, qualified: &str, start: u32, end: u32) {
    let mut n = node(qualified, kind, name, qualified, file, Language::Python, start);
    n.end_line = end;
    ctx.add_node(n);
}

fn reference(name: &str, file: &str, line: u32) -> UnresolvedRef {
    uref("caller", name, EdgeKind::Calls.into(), file, Language::Python, line)
}

fn resolve(ctx: &MemoryContext, r: &UnresolvedRef) -> Option<ResolvedRef> {
    let (receiver, method) = r.reference_name.rsplit_once('.').unwrap();
    match_python_attr_call(receiver, method, r, ctx, &|_| None).expect("the attribute decides this call")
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
fn attr_call_self_constructor_and_same_file_metadata() {
    let (mut ctx, r) = basic("class Handler:\n    def execute(self): pass\nclass Owner:\n    def __init__(self):\n        self.h = Handler()\n    def run(self):\n        self.h.execute()\n", "self.h.execute", 7);
    handler(&mut ctx, "use.py", 1, 2);
    add(&mut ctx, "use.py", NodeKind::Class, "Owner", "Owner", 3, 7);
    let found = edge(resolve(&ctx, &r), "Handler::execute", 0.85);
    assert!(found.metadata.as_ref().and_then(|m| m.get("typeFrom")).is_none());
}

#[test]
fn attr_call_suffix_from_import() {
    let (mut ctx, r) = basic("from moot_memory import MootMemoryHandler\nclass Test:\n    def __init__(self):\n        self.h = MootMemoryHandler()\n    def run(self):\n        self.h.execute()\n", "self.h.execute", 6);
    ctx.add_file("app/moot_memory/moot_memory.py", "class MootMemoryHandler:\n    def execute(self): pass\n");
    add(&mut ctx, "use.py", NodeKind::Class, "Test", "Test", 2, 6);
    add(&mut ctx, "app/moot_memory/moot_memory.py", NodeKind::Class, "MootMemoryHandler", "MootMemoryHandler", 1, 2);
    add(&mut ctx, "app/moot_memory/moot_memory.py", NodeKind::Method, "execute", "MootMemoryHandler::execute", 2, 2);
    edge(resolve(&ctx, &r), "MootMemoryHandler::execute", 0.85);
}

#[test]
fn attr_call_inherited_method() {
    let (mut ctx, r) = basic("class Base:\n    def execute(self): pass\nclass Handler(Base): pass\nclass Owner:\n    h: Handler\n    def run(self):\n        self.h.execute()\n", "self.h.execute", 7);
    add(&mut ctx, "use.py", NodeKind::Class, "Base", "Base", 1, 2);
    add(&mut ctx, "use.py", NodeKind::Method, "execute", "Base::execute", 2, 2);
    add(&mut ctx, "use.py", NodeKind::Class, "Handler", "Handler", 3, 3);
    add(&mut ctx, "use.py", NodeKind::Class, "Owner", "Owner", 4, 7);
    edge(resolve(&ctx, &r), "Base::execute", 0.8);
}

#[test]
fn attr_call_unique_subclass_method() {
    let (mut ctx, r) = basic("class Base: pass\nclass Child(Base):\n    def execute(self): pass\nclass Owner:\n    h: Base\n    def run(self):\n        self.h.execute()\n", "self.h.execute", 7);
    add(&mut ctx, "use.py", NodeKind::Class, "Base", "Base", 1, 1);
    add(&mut ctx, "use.py", NodeKind::Class, "Child", "Child", 2, 3);
    add(&mut ctx, "use.py", NodeKind::Method, "execute", "Child::execute", 3, 3);
    add(&mut ctx, "use.py", NodeKind::Class, "Owner", "Owner", 4, 7);
    edge(resolve(&ctx, &r), "Child::execute", 0.8);
}

#[test]
fn attr_call_runtime_list_is_authoritative_no_edge() {
    let (mut ctx, r) = basic("class Owner:\n    def __init__(self):\n        self.data = []\n    def run(self):\n        self.data.append(x)\n", "self.data.append", 5);
    add(&mut ctx, "use.py", NodeKind::Class, "Owner", "Owner", 1, 5);
    assert!(resolve(&ctx, &r).is_none());
}

#[test]
fn attr_call_absent_attribute_and_deep_chain_stay_open() {
    let (mut ctx, r) = basic("class Owner:\n    def run(self):\n        self.a.b.m()\n", "self.a.b.m", 3);
    add(&mut ctx, "use.py", NodeKind::Class, "Owner", "Owner", 1, 3);
    assert_eq!(match_python_attr_call("self.a", "m", &r, &ctx, &|_: &str| None), None);
    assert_eq!(match_python_attr_call("self.a.b", "m", &r, &ctx, &|_: &str| None), None);
}

#[test]
fn attr_call_project_namespace_alone_stops_fallback() {
    let (mut ctx, r) = basic("import utils\ndef run():\n    utils.x.y()\n", "utils.x.y", 3);
    ctx.add_file("utils.py", "x = 1\n");
    assert!(!resolve_python_module_scope::is_python_outside_module_receiver("utils", &r, &ctx));
    assert_eq!(match_python_attr_call("utils.x", "y", &r, &ctx, &|_: &str| None), Some(None));
}
