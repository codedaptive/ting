// codechi:test rit
use crate::name_match::ExactNameMemo;
use super::exact_name_filter::exact_name_filter;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, Node, NodeKind};

const KINDS: [NodeKind; 8] = [
    NodeKind::Function,
    NodeKind::Method,
    NodeKind::Property,
    NodeKind::Field,
    NodeKind::EnumMember,
    NodeKind::Struct,
    NodeKind::Class,
    NodeKind::Constant,
];

/// The kinds among `KINDS` that the filter keeps for a `kind` reference to `name` written at column 0 of `line`.
fn kept(language: Language, kind: EdgeKind, name: &str, line: Option<&str>, same_name: &[Node]) -> Vec<NodeKind> {
    let mut ctx = MemoryContext::default();
    if let Some(line) = line {
        ctx.add_file("main", line);
    }
    let mut r = uref("caller", name, kind.into(), "main", language, 1);
    r.column = 0;
    let memo = ExactNameMemo::default();
    let admits = exact_name_filter(&r, &ctx, same_name, &memo);
    KINDS
        .into_iter()
        .filter(|&k| admits(&node("n", k, name, name, "other", language, 1)))
        .collect()
}

fn define(signature: &str) -> Node {
    let mut n = node("macro", NodeKind::Constant, "PREFIX", "PREFIX", "macros.h", Language::C, 1);
    n.signature = Some(signature.into());
    n
}

/// Fork name-matcher.ts:14544-14545,14608: a C/C++ call named like a `#define` keeps functions and methods only.
#[test]
fn c_macro_call_keeps_functions_and_methods() {
    for language in [Language::C, Language::Cpp] {
        let kinds = kept(language, EdgeKind::Calls, "PREFIX", None, &[define("#define PREFIX(x) x")]);
        assert_eq!(kinds, [NodeKind::Function, NodeKind::Method], "{language:?}");
    }
}

/// Fork name-matcher.ts:14544-14545: no define namesake, another reference kind, or another language: every kind.
#[test]
fn c_macro_rule_needs_a_define_and_a_c_call() {
    assert_eq!(kept(Language::C, EdgeKind::Calls, "PREFIX", None, &[define("const int PREFIX = 1")]), KINDS);
    assert_eq!(kept(Language::C, EdgeKind::References, "PREFIX", None, &[define("#define PREFIX 1")]), KINDS);
    assert_eq!(kept(Language::Python, EdgeKind::Calls, "PREFIX", None, &[define("#define PREFIX 1")]), KINDS);
}

/// Fork name-matcher.ts:13672,14621-14625: a receiver-less JS-family or Go call drops method, property, field and
/// enum_member.
#[test]
fn bare_js_and_go_calls_drop_type_members() {
    for language in [Language::Javascript, Language::Vue, Language::Go] {
        let kinds = kept(language, EdgeKind::Calls, "it", Some("it('x')"), &[]);
        assert_eq!(kinds, [NodeKind::Function, NodeKind::Struct, NodeKind::Class, NodeKind::Constant], "{language:?}");
    }
}

/// Fork name-matcher.ts:4556-4563,14621-14625: a call through a receiver keeps every kind.
#[test]
fn receiver_calls_keep_type_members() {
    assert_eq!(kept(Language::Javascript, EdgeKind::Calls, "it", Some("a.it('x')"), &[]), KINDS);
    assert_eq!(kept(Language::Go, EdgeKind::Calls, "it", None, &[]), KINDS);
}

/// Fork name-matcher.ts:4500-4507,14502,14625: a bare R call drops a type's members, as ggplot2's `range(data$x)`
/// must not reach a Coord's `range` method; called through its object, `obj$range(x)`, it keeps them.
#[test]
fn bare_r_call_drops_type_members() {
    let method = node("coord-range", NodeKind::Method, "range", "Coord::range", "coord.R", Language::R, 1);
    for (line, keeps) in [("range(data$x)", false), ("obj$range(x)", true)] {
        let mut ctx = MemoryContext::default();
        ctx.add_file("main", line);
        let mut r = uref("caller", "range", EdgeKind::Calls.into(), "main", Language::R, 1);
        r.column = 0;
        assert_eq!(exact_name_filter(&r, &ctx, &[], &ExactNameMemo::default())(&method), keeps, "{line}");
    }
    let kinds = kept(Language::R, EdgeKind::Calls, "range", Some("range(x)"), &[]);
    assert_eq!(kinds, [NodeKind::Function, NodeKind::Struct, NodeKind::Class, NodeKind::Constant]);
    assert_eq!(kept(Language::R, EdgeKind::Calls, "range", Some("obj$range(x)"), &[]), KINDS);
}

/// Fork name-matcher.ts:14626-14627: a bare PHP call keeps functions only; a `$this->` call (:14605) keeps methods
/// only (`php_exact_name_filter`).
#[test]
fn bare_php_call_keeps_functions() {
    assert_eq!(kept(Language::Php, EdgeKind::Calls, "view", Some("view('x')"), &[]), [NodeKind::Function]);
    assert_eq!(kept(Language::Php, EdgeKind::Calls, "view", Some("$this->view()"), &[]), [NodeKind::Method]);
}

/// Fork name-matcher.ts:14505,14628-14629: a Lua/Luau call to a plain name drops methods, without reading the line.
#[test]
fn bare_lua_call_drops_methods() {
    let all_but_method: Vec<NodeKind> = KINDS.into_iter().filter(|&k| k != NodeKind::Method).collect();
    for language in [Language::Lua, Language::Luau] {
        assert_eq!(kept(language, EdgeKind::Calls, "tostring", None, &[]), all_but_method, "{language:?}");
    }
    assert_eq!(kept(Language::Lua, EdgeKind::Calls, "M.x", None, &[]), KINDS);
    assert_eq!(kept(Language::Lua, EdgeKind::References, "tostring", None, &[]), KINDS);
}

/// Fork name-matcher.ts:14565,14579,7940-7961: a bare C# call inside `Current` drops another class's member and keeps
/// its own; a Kotlin call written the same way keeps both.
#[test]
fn csharp_bare_call_keeps_only_members_in_scope() {
    let mut ctx = MemoryContext::default();
    let mut current = node("current", NodeKind::Class, "Current", "Current", "main", Language::Csharp, 1);
    current.end_line = 3;
    ctx.add_node(current);
    ctx.add_file("main", "class Current {\n  void Run() { Helper(); }\n}\n");
    let member =
        |owner: &str| node("m", NodeKind::Method, "Helper", &format!("{owner}::Helper"), "o", Language::Csharp, 1);
    let mut r = uref("caller", "Helper", EdgeKind::Calls.into(), "main", Language::Csharp, 2);
    r.column = 15;
    let memo = ExactNameMemo::default();
    let admits = exact_name_filter(&r, &ctx, &[], &memo);
    assert_eq!((admits(&member("Other")), admits(&member("Current"))), (false, true));
    let mut kotlin = r.clone();
    kotlin.language = Language::Kotlin;
    assert!(exact_name_filter(&kotlin, &ctx, &[], &memo)(&member("Other")));
}

/// Fork name-matcher.ts:14621-14629: other languages keep every kind.
#[test]
fn other_languages_keep_every_kind() {
    for language in [Language::Ruby, Language::Arkts] {
        assert_eq!(kept(language, EdgeKind::Calls, "it", Some("it('x')"), &[]), KINDS, "{language:?}");
    }
}

/// Fork name-matcher.ts:14684-14686: a bare JS-family call to a name its file binds keeps the same-file candidate
/// and drops the other file's; a call through a receiver, or one in another language, keeps both.
#[test]
fn zut_locally_bound_js_name_keeps_own_file_only() {
    let rows = [
        (Language::Typescript, "const f = make();\nf();", 0, (false, true)),
        (Language::Typescript, "const f = make();\nx.f();", 2, (true, true)),
        (Language::Ruby, "f = make\nf()", 0, (true, true)),
    ];
    for (language, source, column, expected) in rows {
        let mut ctx = MemoryContext::default();
        ctx.add_file("main", source);
        let mut r = uref("caller", "f", EdgeKind::Calls.into(), "main", language, 2);
        r.column = column;
        let memo = ExactNameMemo::default();
        let admits = exact_name_filter(&r, &ctx, &[], &memo);
        let candidate = |file: &str| node("f", NodeKind::Function, "f", "f", file, language, 1);
        assert_eq!((admits(&candidate("other")), admits(&candidate("main"))), expected, "{language:?}: {source}");
    }
}

/// Fork name-matcher.ts:14557,14589,8866-8876: httparty's `ConnectionAdapter#connection` reads its local `http`, so
/// the bare `http` inside the class keeps no method outside the class's ancestry: `Request#http` is dropped, a method
/// of the class itself kept. Written in a module body, or as `a.http`, the call keeps both.
#[test]
fn ruby_bare_call_keeps_only_methods_of_its_class_ancestry() {
    let mut ctx = MemoryContext::default();
    let source = "module HTTParty\n  class ConnectionAdapter\n    def connection\n      http = Net::HTTP.new\n      http\n    end\n  end\n\
                  def self.top\n    http\n  end\nend\n";
    ctx.add_file("lib/connection_adapter.rb", source);
    let file = "lib/connection_adapter.rb";
    let mut module = node("mod", NodeKind::Module, "HTTParty", "HTTParty", file, Language::Ruby, 1);
    module.end_line = 11;
    let adapter_qn = "HTTParty::ConnectionAdapter";
    let mut adapter = node("adapter", NodeKind::Class, "ConnectionAdapter", adapter_qn, file, Language::Ruby, 2);
    adapter.end_line = 7;
    ctx.add_node(module);
    ctx.add_node(adapter);
    let method =
        |owner: &str| node("m", NodeKind::Method, "http", &format!("{owner}::http"), "o.rb", Language::Ruby, 1);
    for (name, line, expected) in [("http", 5, (false, true)), ("http", 9, (true, true)), ("a.http", 5, (true, true))] {
        let r = uref("connection", name, EdgeKind::Calls.into(), file, Language::Ruby, line);
        let memo = ExactNameMemo::default();
        let admits = exact_name_filter(&r, &ctx, &[], &memo);
        let got = (admits(&method("HTTParty::Request")), admits(&method("HTTParty::ConnectionAdapter")));
        assert_eq!(got, expected, "{name} at line {line}");
    }
}

mod integration {
    use super::*;

    /// Fork name-matcher.ts:4663-4669: a bare Python call never keeps a method (`4663`); an unbound name keeps every
    /// other kind.
    #[test]
    fn zit_python_bare_call_keeps_non_method_kinds() {
        assert_eq!(
            kept(Language::Python, EdgeKind::Calls, "it", Some("it('x')"), &[]),
            [NodeKind::Function, NodeKind::Property, NodeKind::Field, NodeKind::EnumMember,
             NodeKind::Struct, NodeKind::Class, NodeKind::Constant],
        );
    }

    /// Fork name-matcher.ts:4644-4655,4661-4663: receiver calls and non-Python or non-call refs keep methods.
    #[test]
    fn zit_python_filter_only_applies_to_bare_python_calls() {
        for (text, language, kind) in [
            ("obj.red()", Language::Python, EdgeKind::Calls),
            ("self.red()", Language::Python, EdgeKind::Calls),
            ("cls.red()", Language::Python, EdgeKind::Calls),
            ("red()", Language::Python, EdgeKind::References),
            ("red()", Language::Ruby, EdgeKind::Calls),
        ] {
            let mut ctx = MemoryContext::default();
            ctx.add_file("a.py", text);
            let mut r = uref("caller", "red", kind.into(), "a.py", language, 1);
            r.column = 0;
            let method = node("red", NodeKind::Method, "red", "C::red", "b.py", language, 1);
            assert!(exact_name_filter(&r, &ctx, &[], &ExactNameMemo::default())(&method), "{text} {language:?} {kind:?}");
        }
    }

    /// Fork name-matcher.ts:4669,4879: a module tuple binding blocks another file's variable (C7).
    #[test]
    fn zit_python_c7_module_tuple_binding() {
        let candidate = node("red", NodeKind::Variable, "red", "red", "b.py", Language::Python, 1);
        for (source, line, expected) in [
            ("red, green, yellow, dim = (lambda s: s, lambda s: s,\n    lambda s: s, lambda s: s)\nprint(red(\"x\"))", 3, false),
            ("print(red(\"x\"))", 1, true),
        ] {
            let mut ctx = MemoryContext::default();
            ctx.add_file("a.py", source);
            let mut r = uref("caller", "red", EdgeKind::Calls.into(), "a.py", Language::Python, line);
            r.column = 6;
            assert_eq!(exact_name_filter(&r, &ctx, &[], &ExactNameMemo::default())(&candidate), expected);
        }
    }
}
