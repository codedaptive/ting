// codechi:test rit
//! Exact-name matching: the Scala bare-call member scope filter and the Dart member filters.

use crate::name_match::ExactNameMemo;
use super::match_by_exact_name;
use crate::rust::RustMemo;
use crate::driver::go::GoMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{context_of, node, uref};
use ::shared::{EdgeKind, Language, Node, NodeKind};

fn target(
    language: Language,
    source: &str,
    line: u32,
    name: &str,
    kind: EdgeKind,
    nodes: Vec<Node>,
    other_files: &[(&str, &str)],
) -> Option<String> {
    let file = match language {
        Language::Scala => "main.scala",
        Language::Dart => "main.dart",
        Language::Kotlin => "main.kt",
        _ => unreachable!(),
    };
    let mut ctx: MemoryContext = context_of(nodes);
    ctx.add_file(file, source);
    for (path, text) in other_files {
        ctx.add_file(path, text);
    }
    let mut r = uref("caller", name, kind.into(), file, language, line);
    r.column = u32::try_from(source.lines().nth((line - 1) as usize).unwrap().find(name).unwrap()).unwrap();
    match_by_exact_name(&r, &ctx, &RustMemo::default(), &ExactNameMemo::default(), &GoMemo::default()).map(|m| m.target_node_id)
}

fn member(id: &str, kind: NodeKind, name: &str, qualified: &str, file: &str, lang: Language) -> Node {
    node(id, kind, name, qualified, file, lang, 2)
}

/// Fork name-matcher.ts:7684-7699, 7759-7780: a chain receiver must share a word with a member's owner.
#[test]
fn scala_chain_rejects_unrelated_router_action() {
    let n = member("router-action", NodeKind::Method, "action", "Router::action", "router.scala", Language::Scala);
    assert_eq!(target(Language::Scala, "def run() = {\n  opt[Int](\"n\").action(x)\n}\n", 2, "action", EdgeKind::Calls, vec![n], &[]), None);
}

/// Fork name-matcher.ts:7684-7699, 7759-7780: call and type arguments do not hide a matching receiver word.
#[test]
fn scala_chain_keeps_matching_opt_action() {
    let n = member("opt-action", NodeKind::Method, "action", "Opt::action", "opt.scala", Language::Scala);
    assert_eq!(target(Language::Scala, "def run() = {\n  opt[Int](\"n\").action(x)\n}\n", 2, "action", EdgeKind::Calls, vec![n], &[]), Some("opt-action".into()));
}

/// Fork name-matcher.ts:7701-7702, 7792-7805: a parameter shadows an unrelated field.
#[test]
fn scala_parameter_rejects_other_files_field() {
    let caller = node("caller", NodeKind::Function, "run", "run", "main.scala", Language::Scala, 1);
    let field = member("holder-f", NodeKind::Field, "f", "Holder::f", "holder.scala", Language::Scala);
    assert_eq!(target(Language::Scala, "def run(f: Boolean => Int) = {\n  f(true)\n}\n", 2, "f", EdgeKind::Calls, vec![caller, field], &[]), None);
}

/// Fork name-matcher.ts:7714-7727, 7829-7856: an enclosing type sees its inherited members.
#[test]
fn scala_extends_with_keeps_inherited_helper() {
    let b = node("b", NodeKind::Class, "B", "B", "main.scala", Language::Scala, 1);
    let helper = member("a-helper", NodeKind::Method, "helper", "A::helper", "a.scala", Language::Scala);
    assert_eq!(target(Language::Scala, "class B extends A with T {\n  def run() = helper()\n}\n", 2, "helper", EdgeKind::Calls, vec![b, helper], &[]), Some("a-helper".into()));
}

/// Fork name-matcher.ts:7704-7708, 7901-7918: a wildcard import brings the owner's member into scope.
#[test]
fn scala_wildcard_import_keeps_utils_bar() {
    let b = node("b", NodeKind::Class, "B", "B", "main.scala", Language::Scala, 2);
    let bar = member("utils-bar", NodeKind::Method, "bar", "Utils::bar", "utils.scala", Language::Scala);
    assert_eq!(target(Language::Scala, "import Utils._\nclass B {\n  def run() = bar()\n}\n", 3, "bar", EdgeKind::Calls, vec![b, bar], &[]), Some("utils-bar".into()));
}

/// Fork name-matcher.ts:7704-7727: an unrelated member is not visible inside an enclosing class.
#[test]
fn scala_without_import_rejects_utils_bar() {
    let b = node("b", NodeKind::Class, "B", "B", "main.scala", Language::Scala, 1);
    let bar = member("utils-bar", NodeKind::Method, "bar", "Utils::bar", "utils.scala", Language::Scala);
    assert_eq!(target(Language::Scala, "class B {\n  def run() = bar()\n}\n", 2, "bar", EdgeKind::Calls, vec![b, bar], &[]), None);
}

/// Fork name-matcher.ts:14551, 14596, 5076-5078, 5137-5158: a top-level call has no class hierarchy.
#[test]
fn dart_top_level_call_rejects_context_equals() {
    let equals = member("context-equals", NodeKind::Method, "equals", "Context::equals", "context.dart", Language::Dart);
    assert_eq!(target(Language::Dart, "void main() {\n  equals(a, b);\n}\n", 2, "equals", EdgeKind::Calls, vec![equals], &[]), None);
}

/// Fork name-matcher.ts:5076-5078, 5113-5128, 5137-5158: a subclass sees its inherited method.
#[test]
fn dart_subclass_keeps_cubit_emit() {
    let class = node("my-cubit", NodeKind::Class, "MyCubit", "MyCubit", "main.dart", Language::Dart, 1);
    let emit = member("cubit-emit", NodeKind::Method, "emit", "Cubit::emit", "cubit.dart", Language::Dart);
    assert_eq!(target(Language::Dart, "class MyCubit extends Cubit {\n  void run(x) { emit(x); }\n}\n", 2, "emit", EdgeKind::Calls, vec![class, emit], &[]), Some("cubit-emit".into()));
}

fn dart_constructor() -> Node {
    let mut n = member("provider-value", NodeKind::Method, "value", "BlocProvider::value", "provider.dart", Language::Dart);
    n.start_column = 2;
    n
}

/// Fork name-matcher.ts:14601, 5089-5103: a named constructor is not a bare call target.
#[test]
fn dart_bare_call_rejects_named_constructor() {
    assert_eq!(target(Language::Dart, "void main() {\n  value(x);\n}\n", 2, "value", EdgeKind::Calls, vec![dart_constructor()], &[("provider.dart", "class BlocProvider {\n  const BlocProvider.value(x);\n}\n")]), None);
}

/// Fork name-matcher.ts:14601, 5089-5103: the constructor exclusion also applies to references.
#[test]
fn dart_reference_rejects_named_constructor() {
    assert_eq!(target(Language::Dart, "void main() {\n  use(value);\n}\n", 2, "value", EdgeKind::References, vec![dart_constructor()], &[("provider.dart", "class BlocProvider {\n  const BlocProvider.value(x);\n}\n")]), None);
}

/// Fork name-matcher.ts:14602, 5185-5187: an enum member outside the hierarchy is not a bare call target.
#[test]
fn dart_bare_call_rejects_enum_value() {
    let info = member("rule-info", NodeKind::EnumMember, "info", "LinterRuleState::info", "rule.dart", Language::Dart);
    assert_eq!(target(Language::Dart, "void main() {\n  info(message);\n}\n", 2, "info", EdgeKind::Calls, vec![info], &[]), None);
}

/// Fork name-matcher.ts:14596, 5175-5177: an unowned function is not a type member.
#[test]
fn dart_bare_call_keeps_top_level_function() {
    let info = member("top-info", NodeKind::Function, "info", "info", "logger.dart", Language::Dart);
    assert_eq!(target(Language::Dart, "void main() {\n  info(message);\n}\n", 2, "info", EdgeKind::Calls, vec![info], &[]), Some("top-info".into()));
}

/// Fork name-matcher.ts:14551-14566, 14596: the Dart and Scala filters do not change Kotlin calls.
#[test]
fn kotlin_bare_call_still_keeps_method_namesake() {
    let method = member("context-equals", NodeKind::Method, "equals", "Context::equals", "context.kt", Language::Kotlin);
    assert_eq!(target(Language::Kotlin, "fun main() {\n  equals(a, b)\n}\n", 2, "equals", EdgeKind::Calls, vec![method], &[]), Some("context-equals".into()));
}
