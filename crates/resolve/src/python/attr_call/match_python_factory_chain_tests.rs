// codechi:test rit
use super::match_python_factory_chain;
use ::resolve_base::context::{MemoryContext, ResolutionContext};
use ::resolve_base::test_support::{node, uref};
use ::resolve_base::types::ResolvedBy;
use ::shared::{EdgeKind, Language, NodeKind};

fn zut_match_python_factory_chain(name: &str, expected: Option<(&str, ResolvedBy, f64)>) {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", "class Handler:\n    def execute(self): pass\nclass Base:\n    def execute(self): pass\nclass Child(Base): pass\nclass handler:\n    def execute(self): pass\ndef make_handler() -> Handler:\n    pass\ndef caller():\n    pass\n");
    for (kind, name, qualified, start, end) in [
        (NodeKind::Class, "Handler", "Handler", 1, 2),
        (NodeKind::Method, "execute", "Handler::execute", 2, 2),
        (NodeKind::Class, "Base", "Base", 3, 4),
        (NodeKind::Method, "execute", "Base::execute", 4, 4),
        (NodeKind::Class, "Child", "Child", 5, 5),
        (NodeKind::Class, "handler", "handler", 6, 7),
        (NodeKind::Method, "execute", "handler::execute", 7, 7),
        (NodeKind::Function, "caller", "caller", 10, 11),
    ] {
        let mut n = node(qualified, kind, name, qualified, "a.py", Language::Python, start);
        n.end_line = end;
        ctx.add_node(n);
    }
    let mut factory = node("make_handler", NodeKind::Function, "make_handler", "make_handler", "a.py", Language::Python, 8);
    factory.end_line = 9;
    factory.signature = Some("() -> Handler".into());
    ctx.add_node(factory);
    let r = uref("caller", name, EdgeKind::Calls.into(), "a.py", Language::Python, 11);
    let got = match_python_factory_chain(&r, &ctx).map(|hit| {
        let target = ctx.get_node_by_id(&hit.target_node_id).unwrap();
        (target.qualified_name, hit.resolved_by, hit.confidence)
    });
    assert_eq!(got, expected.map(|(target, by, confidence)| (target.to_owned(), by, confidence)), "{name}");
}

macro_rules! cases {
    ($( $case:ident: $name:literal => $expected:expr ),+ $(,)?) => {
        $(#[test] fn $case() { zut_match_python_factory_chain($name, $expected); })+
    };
}

cases! {
    zut_factory_chain_own: "Handler().execute" => Some(("Handler::execute", ResolvedBy::InstanceMethod, 0.85)),
    zut_factory_chain_inherited: "Child().execute" => Some(("Base::execute", ResolvedBy::InstanceMethod, 0.8)),
    zut_factory_chain_function: "make_handler().execute" => Some(("Handler::execute", ResolvedBy::InstanceMethod, 0.85)),
    zut_factory_chain_lowercase_class: "handler().execute" => None,
    zut_factory_chain_missing_method: "Handler().missing" => None,
}
