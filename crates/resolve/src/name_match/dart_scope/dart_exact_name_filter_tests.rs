// codechi:test rit
//! Fork `name-matcher.ts:14551, 14596-14602`: the Dart filter's member, constructor and type value branches.

use crate::name_match::ExactNameMemo;
use super::dart_exact_name_filter::dart_exact_name_filter;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

/// Whether the filter for `name` written on line 2 of `main.dart` (`source`) keeps `n`; `None` when it does not apply.
fn keeps(source: &str, name: &str, kind: EdgeKind, language: Language, n: &Node, nodes: Vec<Node>) -> Option<bool> {
    let mut ctx = MemoryContext::default();
    ctx.add_file("main.dart", source);
    ctx.add_file("provider.dart", "class BlocProvider {\n  const BlocProvider.value(x);\n}\n");
    ctx.add_file("cubit.dart", "class Cubit {\n  void emit(x) {}\n}\n");
    for extra in nodes {
        ctx.add_node(extra);
    }
    let mut r = uref("caller", name, kind.into(), "main.dart", language, 2);
    r.column = source.lines().nth(1).and_then(|l| l.find(name)).and_then(|c| u32::try_from(c).ok()).unwrap_or(0);
    dart_exact_name_filter(&r, &ctx, &ExactNameMemo::default()).map(|keep| keep(n))
}

fn of(kind: NodeKind, qualified: &str, file: &str, line: u32) -> Node {
    let name = qualified.rsplit("::").next().unwrap_or(qualified);
    node("n", kind, name, qualified, file, Language::Dart, line)
}

fn constructor() -> Node {
    let mut n = of(NodeKind::Method, "BlocProvider::value", "provider.dart", 2);
    n.start_column = 2;
    n
}

const MAIN: &str = "void main() {\n  emit(x);\n}\n";
const IN_CUBIT: &str = "class MyCubit extends Cubit {\n  void run(x) { emit(x); }\n}\n";

fn my_cubit() -> Vec<Node> {
    vec![of(NodeKind::Class, "MyCubit", "main.dart", 1)]
}

#[test]
fn does_not_apply_to_another_language() {
    let n = of(NodeKind::Method, "Cubit::emit", "cubit.dart", 2);
    assert_eq!(keeps(MAIN, "emit", EdgeKind::Calls, Language::Kotlin, &n, vec![]), None);
}

#[test]
fn a_bare_call_outside_any_class_drops_a_method() {
    let n = of(NodeKind::Method, "Cubit::emit", "cubit.dart", 2);
    assert_eq!(keeps(MAIN, "emit", EdgeKind::Calls, Language::Dart, &n, vec![]), Some(false));
}

#[test]
fn a_bare_call_inside_a_subclass_keeps_the_inherited_method() {
    let n = of(NodeKind::Method, "Cubit::emit", "cubit.dart", 2);
    assert_eq!(keeps(IN_CUBIT, "emit", EdgeKind::Calls, Language::Dart, &n, my_cubit()), Some(true));
}

#[test]
fn a_chain_link_keeps_a_method_out_of_scope() {
    let n = of(NodeKind::Method, "Cubit::emit", "cubit.dart", 2);
    assert_eq!(keeps("void main() {\n  bloc.emit(x);\n}\n", "emit", EdgeKind::Calls, Language::Dart, &n, vec![]), Some(true));
}

#[test]
fn a_reference_keeps_a_method_out_of_scope() {
    let n = of(NodeKind::Method, "Cubit::emit", "cubit.dart", 2);
    assert_eq!(keeps("void main() {\n  use(emit);\n}\n", "emit", EdgeKind::References, Language::Dart, &n, vec![]), Some(true));
}

#[test]
fn every_dart_reference_drops_a_named_constructor() {
    let src = "void main() {\n  use(value);\n}\n";
    assert_eq!(keeps(src, "value", EdgeKind::References, Language::Dart, &constructor(), vec![]), Some(false));
    assert_eq!(keeps("void main() {\n  a.value(x);\n}\n", "value", EdgeKind::Calls, Language::Dart, &constructor(), vec![]), Some(false));
}

#[test]
fn a_bare_call_drops_an_owned_value_out_of_scope_and_keeps_one_in_scope() {
    let info = of(NodeKind::EnumMember, "LinterRuleState::info", "rule.dart", 2);
    assert_eq!(keeps("void main() {\n  info(m);\n}\n", "info", EdgeKind::Calls, Language::Dart, &info, vec![]), Some(false));
    let state = vec![of(NodeKind::Enum, "LinterRuleState", "main.dart", 1)];
    let src = "enum LinterRuleState {\n  info; void f() { info(m); }\n}\n";
    assert_eq!(keeps(src, "info", EdgeKind::Calls, Language::Dart, &info, state), Some(true));
}

#[test]
fn a_bare_call_keeps_a_top_level_function_and_an_unowned_value() {
    let src = "void main() {\n  info(m);\n}\n";
    let function = of(NodeKind::Function, "info", "logger.dart", 1);
    assert_eq!(keeps(src, "info", EdgeKind::Calls, Language::Dart, &function, vec![]), Some(true));
    let constant = of(NodeKind::Constant, "info", "logger.dart", 1);
    assert_eq!(keeps(src, "info", EdgeKind::Calls, Language::Dart, &constant, vec![]), Some(true));
}
