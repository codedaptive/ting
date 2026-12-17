// codechi:test rit
//! C# exact-name scope and arity rules at the public matching boundary.

use crate::name_match::{match_by_exact_name, ExactNameMemo};
use crate::rust::RustMemo;
use crate::driver::go::GoMemo;
use ::resolve_base::test_support::{context_of, node, uref};
use ::shared::{EdgeKind, Language, Node, NodeKind};

fn target(
    lang: Language,
    source: &str,
    line: u32,
    name: &str,
    kind: EdgeKind,
    nodes: Vec<Node>,
    files: &[(&str, &str)],
) -> Option<String> {
    let mut ctx = context_of(nodes);
    ctx.add_file("main.cs", source);
    for (path, text) in files {
        ctx.add_file(path, text);
    }
    let mut r = uref("caller", name, kind.into(), "main.cs", lang, line);
    r.column = source.lines().nth((line - 1) as usize).unwrap().find(name).unwrap() as u32;
    match_by_exact_name(&r, &ctx, &RustMemo::default(), &ExactNameMemo::default(), &GoMemo::default())
        .map(|m| m.target_node_id)
}

fn class(id: &str, name: &str, qn: &str, file: &str, lang: Language, line: u32, end: u32) -> Node {
    let mut n = node(id, NodeKind::Class, name, qn, file, lang, line);
    n.end_line = end;
    n
}

fn method(owner: &str, lang: Language) -> Node {
    node("helper", NodeKind::Method, "Helper", &format!("{owner}::Helper"), "other.cs", lang, 1)
}

// Fork name-matcher.ts:14565,14579,7940-7960.
#[test]
fn csharp_exact_name_bare_call_refuses_unrelated_member() {
    let source = "class Current {\n  void Run() { Helper(); }\n}\n";
    assert_eq!(target(Language::Csharp, source, 2, "Helper", EdgeKind::Calls,
        vec![class("current", "Current", "Current", "main.cs", Language::Csharp, 1, 3), method("Other", Language::Csharp)], &[]), None);
}

// Fork name-matcher.ts:14565,14579,7940-7960.
#[test]
fn csharp_exact_name_bare_reference_refuses_unrelated_member() {
    let source = "class Current {\n  void Run() { Use(Helper); }\n}\n";
    assert_eq!(target(Language::Csharp, source, 2, "Helper", EdgeKind::References,
        vec![class("current", "Current", "Current", "main.cs", Language::Csharp, 1, 3), method("Other", Language::Csharp)], &[]), None);
}

// Fork name-matcher.ts:14579,7946-7958.
#[test]
fn csharp_exact_name_keeps_enclosing_member() {
    let source = "class Current {\n  void Run() { Helper(); }\n}\n";
    assert_eq!(target(Language::Csharp, source, 2, "Helper", EdgeKind::Calls,
        vec![class("current", "Current", "Current", "main.cs", Language::Csharp, 1, 3), method("Current", Language::Csharp)], &[]), Some("helper".into()));
}

// Fork name-matcher.ts:14579,7952-7986.
#[test]
fn csharp_exact_name_keeps_base_member() {
    let source = "class Current : Base {\n  void Run() { Helper(); }\n}\n";
    assert_eq!(target(Language::Csharp, source, 2, "Helper", EdgeKind::Calls,
        vec![class("current", "Current", "Current", "main.cs", Language::Csharp, 1, 3), method("Base", Language::Csharp)], &[]), Some("helper".into()));
}

// Fork name-matcher.ts:14579,7945,7995-8003.
#[test]
fn csharp_exact_name_keeps_static_using_member() {
    let source = "using static Tools;\nclass Current {\n  void Run() { Helper(); }\n}\n";
    assert_eq!(target(Language::Csharp, source, 3, "Helper", EdgeKind::Calls,
        vec![class("current", "Current", "Current", "main.cs", Language::Csharp, 2, 4), method("Tools", Language::Csharp)], &[]), Some("helper".into()));
}

// Fork name-matcher.ts:14579,7943,8828-8850.
#[test]
fn csharp_exact_name_chain_receiver_is_not_judged() {
    let source = "class Current {\n  void Run() { other.Helper(); }\n}\n";
    assert_eq!(target(Language::Csharp, source, 2, "Helper", EdgeKind::Calls,
        vec![class("current", "Current", "Current", "main.cs", Language::Csharp, 1, 3), method("Other", Language::Csharp)], &[]), Some("helper".into()));
}

// Fork name-matcher.ts:14565,14579: guard the other language.
#[test]
fn csharp_exact_name_member_filter_leaves_kotlin_unchanged() {
    let source = "class Current {\n  fun run() { Helper() }\n}\n";
    assert_eq!(target(Language::Kotlin, source, 2, "Helper", EdgeKind::Calls,
        vec![class("current", "Current", "Current", "main.cs", Language::Kotlin, 1, 3), method("Other", Language::Kotlin)], &[]), Some("helper".into()));
}

fn nested(lang: Language, include_own: bool) -> Vec<Node> {
    let mut nodes = vec![
        class("first", "First", "First", "main.cs", lang, 1, 3),
        class("wrong", "Source", "First::Source", "main.cs", lang, 2, 2),
        class("second", "Second", "Second", "main.cs", lang, 4, 7),
    ];
    if include_own {
        nodes.push(class("own", "Source", "Second::Source", "main.cs", lang, 5, 5));
    }
    nodes
}

// Fork name-matcher.ts:14678-14679,8262-8275.
#[test]
fn csharp_exact_name_nested_type_refuses_other_owner() {
    let source = "class First {\n class Source {}\n}\nclass Second {\n void Run() {\n  new Source();\n }\n}\n";
    assert_eq!(target(Language::Csharp, source, 6, "Source", EdgeKind::Instantiates, nested(Language::Csharp, false), &[]), None);
}

// Fork name-matcher.ts:14678-14679,8262-8271.
#[test]
fn csharp_exact_name_nested_type_selects_own_reference() {
    let source = "class First {\n class Source {}\n}\nclass Second {\n class Source {}\n void Run() { new Source(); }\n}\n";
    assert_eq!(target(Language::Csharp, source, 6, "Source", EdgeKind::References, nested(Language::Csharp, true), &[]), Some("own".into()));
}

// Fork name-matcher.ts:14678-14679,8272-8317.
#[test]
fn csharp_exact_name_nested_type_keeps_inherited_owner() {
    let source = "class Base {\n class Source {}\n}\nclass Derived : Base {\n void Run() { new Source(); }\n}\n";
    let nodes = vec![class("base", "Base", "Base", "main.cs", Language::Csharp, 1, 3),
        class("source", "Source", "Base::Source", "main.cs", Language::Csharp, 2, 2),
        class("derived", "Derived", "Derived", "main.cs", Language::Csharp, 4, 6)];
    assert_eq!(target(Language::Csharp, source, 5, "Source", EdgeKind::Instantiates, nodes, &[]), Some("source".into()));
}

// Fork name-matcher.ts:14678: guard the other language.
#[test]
fn csharp_exact_name_nested_filter_leaves_kotlin_unchanged() {
    let source = "class First {\n class Source {}\n}\nclass Second {\n fun run() {\n  Source()\n }\n}\n";
    assert_eq!(target(Language::Kotlin, source, 6, "Source", EdgeKind::References, nested(Language::Kotlin, false), &[]), Some("wrong".into()));
}

fn task(lang: Language, qn: &str) -> Node {
    class("task", "Task", qn, "task.cs", lang, 2, 2)
}

// Fork name-matcher.ts:14679,8148-8158.
#[test]
fn csharp_exact_name_type_outside_namespace_is_refused() {
    assert_eq!(target(Language::Csharp, "namespace B;\nclass C { Task x; }\n", 2, "Task", EdgeKind::References,
        vec![task(Language::Csharp, "A.Tests::Task")], &[("task.cs", "namespace A.Tests;\nclass Task {}\n")]), None);
}

// Fork name-matcher.ts:14679,8052-8068,8158.
#[test]
fn csharp_exact_name_type_imported_namespace_is_visible() {
    assert_eq!(target(Language::Csharp, "using A.Tests;\nnamespace B;\nclass C { Task x; }\n", 3, "Task", EdgeKind::References,
        vec![task(Language::Csharp, "A.Tests::Task")], &[("task.cs", "namespace A.Tests;\nclass Task {}\n")]), Some("task".into()));
}

// Fork name-matcher.ts:14679,8157.
#[test]
fn csharp_exact_name_type_visible_in_child_namespace() {
    assert_eq!(target(Language::Csharp, "namespace A.Tests.Inner;\nclass C { Task x; }\n", 2, "Task", EdgeKind::References,
        vec![task(Language::Csharp, "A.Tests::Task")], &[("task.cs", "namespace A.Tests;\nclass Task {}\n")]), Some("task".into()));
}

// Fork name-matcher.ts:14679,8064-8067,8154-8156.
#[test]
fn csharp_exact_name_type_matching_alias_is_visible() {
    assert_eq!(target(Language::Csharp, "using Task = A.Tests.Task;\nnamespace B;\nclass C { Task x; }\n", 3, "Task", EdgeKind::References,
        vec![task(Language::Csharp, "A.Tests::Task")], &[("task.cs", "namespace A.Tests;\nclass Task {}\n")]), Some("task".into()));
}

// Fork name-matcher.ts:14679,8154-8156: an alias overrides even an imported namespace.
#[test]
fn csharp_exact_name_type_different_alias_refuses_imported_namesake() {
    assert_eq!(target(Language::Csharp, "using A.Tests;\nusing Task = Other.Task;\nnamespace B;\nclass C { Task x; }\n", 4, "Task", EdgeKind::References,
        vec![task(Language::Csharp, "A.Tests::Task")], &[("task.cs", "namespace A.Tests;\nclass Task {}\n")]), None);
}

// Fork name-matcher.ts:14679,8149-8150.
#[test]
fn csharp_exact_name_global_type_visible_everywhere() {
    assert_eq!(target(Language::Csharp, "namespace B;\nclass C { Task x; }\n", 2, "Task", EdgeKind::References,
        vec![task(Language::Csharp, "Task")], &[("task.cs", "class Task {}\n")]), Some("task".into()));
}

// Fork name-matcher.ts:14678-14679: guard the other language.
#[test]
fn csharp_exact_name_namespace_filter_leaves_kotlin_unchanged() {
    assert_eq!(target(Language::Kotlin, "package B\nclass C { val x: Task }\n", 2, "Task", EdgeKind::References,
        vec![task(Language::Kotlin, "A.Tests::Task")], &[]), Some("task".into()));
}

// Fork name-matcher.ts:14680,8249-8253.
#[test]
fn csharp_exact_name_generic_instantiation_refuses_nongeneric_type() {
    assert_eq!(target(Language::Csharp, "class C {\n void Run() { new List<int>(); }\n}\n", 2, "List", EdgeKind::Instantiates,
        vec![class("list", "List", "List", "list.cs", Language::Csharp, 1, 1)], &[("list.cs", "class List {}\n")]), None);
}

// Fork name-matcher.ts:14680,8200-8215,8249-8253.
#[test]
fn csharp_exact_name_generic_instantiation_keeps_matching_type() {
    assert_eq!(target(Language::Csharp, "class C {\n void Run() { new List<int>(); }\n}\n", 2, "List", EdgeKind::Instantiates,
        vec![class("list", "List", "List", "list.cs", Language::Csharp, 1, 1)], &[("list.cs", "class List<T> {}\n")]), Some("list".into()));
}

// Fork name-matcher.ts:14680: guard the other language.
#[test]
fn csharp_exact_name_arity_filter_leaves_kotlin_unchanged() {
    assert_eq!(target(Language::Kotlin, "class C {\n fun run() { List<Int>() }\n}\n", 2, "List", EdgeKind::Instantiates,
        vec![class("list", "List", "List", "list.cs", Language::Kotlin, 1, 1)], &[("list.cs", "class List {}\n")]), Some("list".into()));
}

// Fork name-matcher.ts:4594-4629,14546,14609: a .NET type position drops a namesake property or constructor; Razor
// sample InMemoryToast.cs:12 and CountdownTimer.cs:19 (Blazored/Toast).
#[test]
fn csharp_exact_name_type_position_drops_members() {
    let type_file = ("type.cs", "namespace N;\nclass ToastParameters {}\n");
    let owner = || class("owner", "InMemoryToast", "N::InMemoryToast", "main.cs", Language::Csharp, 2, 4);
    let property = || node("prop", NodeKind::Property, "ToastParameters", "N::InMemoryToast::ToastParameters", "main.cs", Language::Csharp, 3);
    let parameters = || class("type", "ToastParameters", "N::ToastParameters", "type.cs", Language::Csharp, 2, 2);
    let timer = || class("timer", "CountdownTimer", "N::CountdownTimer", "main.cs", Language::Csharp, 2, 5);
    let ctor = || node("ctor", NodeKind::Method, "CountdownTimer", "N::CountdownTimer::CountdownTimer", "main.cs", Language::Csharp, 3);
    let toast = "namespace N;\nclass InMemoryToast {\n    public ToastParameters? ToastParameters { get; set; }\n}\n";
    let read = "namespace N;\nclass InMemoryToast {\n    void Run() { Use(ToastParameters); }\n}\n";
    let countdown = "namespace N;\nclass CountdownTimer {\n    internal CountdownTimer(int t) {}\n    internal CountdownTimer OnTick(int d) { return this; }\n}\n";
    let rows = [
        ("property type", toast, 3, "ToastParameters", EdgeKind::References, vec![owner(), property(), parameters()], Some("type")),
        ("member read keeps the property", read, 3, "ToastParameters", EdgeKind::References, vec![owner(), property(), parameters()], Some("prop")),
        ("return type", countdown, 4, "CountdownTimer", EdgeKind::Returns, vec![timer(), ctor()], Some("timer")),
    ];
    for (label, source, line, name, kind, nodes, expected) in rows {
        assert_eq!(target(Language::Csharp, source, line, name, kind, nodes, &[type_file]).as_deref(), expected, "{label}");
    }
}
