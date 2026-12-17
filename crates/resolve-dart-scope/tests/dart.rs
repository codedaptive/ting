//! Dart member scope for calls without a written receiver.
use resolve_base_model::context::ResolutionContext;
use resolve_context_memory::context_of;
use resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use resolve_dart_scope::dart_exact_name_filter;
use resolve_name_memo::ExactNameMemo;
use shared_model::{EdgeKind, Language, Node, NodeKind};

fn target(source: &str, name: &str, nodes: Vec<Node>, provider: Option<&str>) -> Option<String> {
    let mut ctx = context_of(nodes);
    ctx.add_file("main.dart", source);
    if let Some(code) = provider {
        ctx.add_file("provider.dart", code);
    }
    let mut r = uref("caller", name, EdgeKind::Calls.into(), "main.dart", Language::Dart, 2);
    r.column = source.lines().nth(1).unwrap().find(name).unwrap() as u32;
    let memo = ExactNameMemo::default();
    let admits = dart_exact_name_filter(&r, &ctx, &memo).expect("Dart call");
    let mut matches = ctx.get_nodes_by_name(name).into_iter().filter(|n| admits(n));
    let first = matches.next().map(|n| n.id);
    assert!(matches.next().is_none(), "a namesake escaped the scope filter");
    first
}

fn dart_constructor() -> Node {
    let mut n = node("provider-value", NodeKind::Method, "value", "BlocProvider::value", "provider.dart", Language::Dart, 2);
    n.start_column = 2;
    n
}

#[test]
fn dart_subclass_keeps_cubit_emit() {
    let class = node("my-cubit", NodeKind::Class, "MyCubit", "MyCubit", "main.dart", Language::Dart, 1);
    let emit = node("cubit-emit", NodeKind::Method, "emit", "Cubit::emit", "cubit.dart", Language::Dart, 2);
    assert_eq!(target("class MyCubit extends Cubit {\n  void run(x) { emit(x); }\n}\n", "emit", vec![class, emit], None), Some("cubit-emit".into()));
}

#[test]
fn dart_bare_call_rejects_named_constructor() {
    assert_eq!(target("void main() {\n  value(x);\n}\n", "value", vec![dart_constructor()], Some("class BlocProvider {\n  const BlocProvider.value(x);\n}\n")), None);
}
