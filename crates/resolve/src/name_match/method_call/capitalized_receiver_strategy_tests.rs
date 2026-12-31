// codechi:test rit
//! A call on an instance named after its class.

use crate::name_match::ExactNameMemo;
use super::capitalized_receiver_strategy::capitalized_receiver_strategy;
use ::resolve_base::context::ResolutionContext;
use crate::test_support::swift_project;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::ResolvedBy;
use ::shared::EdgeKind;
use ::shared::Language;

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_receiver_whose_capitalized_name_is_a_class() {
    let ctx = swift_project(&[(
        "Sources/A/Store.swift",
        "final class Store {\n    func contains(_ id: Int) -> Bool { false }\n}\nfinal class Bag {\n    func contains(_ id: Int) -> Bool { true }\n}\n",
    )]);
    let r = uref(
        "c",
        "store.contains",
        EdgeKind::Calls.into(),
        "Sources/A/Use.swift",
        Language::Swift,
        1,
    );
    let m = capitalized_receiver_strategy("store", "contains", &r, &ctx, &ExactNameMemo::default()).expect("resolved");
    assert_eq!(
        (m.confidence, m.resolved_by, m.by_name),
        (0.8, ResolvedBy::InstanceMethod, true)
    );
    assert_eq!(
        ctx.get_node_by_id(&m.target_node_id)
            .unwrap()
            .qualified_name,
        "Store::contains"
    );
    assert!(capitalized_receiver_strategy("Store", "contains", &r, &ctx, &ExactNameMemo::default()).is_none());
    assert!(capitalized_receiver_strategy("tape", "contains", &r, &ctx, &ExactNameMemo::default()).is_none());
    assert!(capitalized_receiver_strategy("", "contains", &r, &ctx, &ExactNameMemo::default()).is_none());
}

fn php(kind: ::shared::NodeKind, qn: &str, file: &str, start: u32, end: u32) -> ::shared::Node {
    let name = qn.rsplit("::").next().unwrap_or(qn);
    let mut n = ::resolve_base::test_support::node(qn, kind, name, qn, file, Language::Php, start);
    n.end_line = end;
    n
}

/// Two `Mailer`s, the vendor's indexed first; Drupal's `Theme`, which extends `Extension`; and, when `second_theme`,
/// another namespace's `Theme`.
fn php_project(second_theme: bool) -> ::resolve_base::context::MemoryContext {
    use ::shared::NodeKind::{Class, Method};
    let mut ctx = ::resolve_base::context::MemoryContext::default();
    let files = [
        ("lib/Mailer.php", "<?php\nnamespace Vendor\\Lib;\nclass Mailer {\n    function send() {}\n}\n"),
        ("src/Mail/Mailer.php", "<?php\nnamespace App\\Mail;\nclass Mailer {\n    function send() {}\n}\n"),
        ("src/Use.php", "<?php\nnamespace Drupal\\Mod;\nuse App\\Mail\\Mailer;\n$mailer->send();\n$theme->getName();\n"),
        ("core/Theme.php", "<?php\nnamespace Drupal\\Core;\nclass Theme extends Extension {\n    function own() {}\n}\n"),
        ("core/Extension.php", "<?php\nnamespace Drupal\\Core;\nclass Extension {\n    function getName() {}\n}\n"),
        ("other/Theme.php", "<?php\nnamespace Other;\nclass Theme {\n}\n"),
    ];
    for (path, text) in files {
        ctx.add_file(path, text);
    }
    let mut nodes = vec![
        php(Class, "Vendor\\Lib::Mailer", "lib/Mailer.php", 3, 5),
        php(Method, "Vendor\\Lib::Mailer::send", "lib/Mailer.php", 4, 4),
        php(Class, "App\\Mail::Mailer", "src/Mail/Mailer.php", 3, 5),
        php(Method, "App\\Mail::Mailer::send", "src/Mail/Mailer.php", 4, 4),
        php(Class, "Drupal\\Core::Theme", "core/Theme.php", 3, 5),
        php(Method, "Drupal\\Core::Theme::own", "core/Theme.php", 4, 4),
        php(Class, "Drupal\\Core::Extension", "core/Extension.php", 3, 5),
        php(Method, "Drupal\\Core::Extension::getName", "core/Extension.php", 4, 4),
    ];
    if second_theme {
        nodes.push(php(Class, "Other::Theme", "other/Theme.php", 3, 4));
    }
    for n in nodes {
        ctx.add_node(n);
    }
    ctx
}

/// Fork name-matcher.ts:25252-25253, 25274-25275: the class the file names first; a class it cannot name gives its own
/// method, or an inherited one only when it is the one PHP class of its name. Each row: a second `Theme` or not,
/// receiver, method, and the id of the method reached.
#[test]
fn a_php_receiver_named_after_a_class_the_file_names_first() {
    let r = uref("c", "send", EdgeKind::Calls.into(), "src/Use.php", Language::Php, 4);
    let rows = [
        (false, "mailer", "send", Some("App\\Mail::Mailer::send")),
        (false, "theme", "getName", Some("Drupal\\Core::Extension::getName")),
        (true, "theme", "getName", None),
        (true, "theme", "own", Some("Drupal\\Core::Theme::own")),
    ];
    for (second_theme, receiver, method, expected) in rows {
        let ctx = php_project(second_theme);
        let m = capitalized_receiver_strategy(receiver, method, &r, &ctx, &ExactNameMemo::default());
        if let Some(m) = &m {
            assert_eq!((m.confidence, m.resolved_by, m.by_name), (0.8, ResolvedBy::InstanceMethod, true));
        }
        assert_eq!(m.map(|m| m.target_node_id), expected.map(String::from), "{second_theme} {receiver}.{method}");
    }
}

/// Fork name-matcher.ts:25276-25277: for a C# standard method name only the class's own method counts; another name
/// still reaches an inherited one. Each row: the method and the method reached.
#[test]
fn a_csharp_standard_name_takes_only_the_classs_own_method() {
    use ::shared::NodeKind::{Class, Method};
    let cs = |kind, qn: &str, start, end| {
        let name = qn.rsplit("::").next().unwrap_or(qn);
        let mut n = ::resolve_base::test_support::node(qn, kind, name, qn, "Year.cs", Language::Csharp, start);
        n.end_line = end;
        n
    };
    let mut ctx = ::resolve_base::context::MemoryContext::default();
    ctx.add_file("Year.cs", "class Year : Period\n{\n    public int Add(int n) { return n; }\n}\nclass Period\n{\n    public string ToString() { return \"\"; }\n    public int Span() { return 0; }\n}\n");
    for n in [
        cs(Class, "Year", 1, 4),
        cs(Method, "Year::Add", 3, 3),
        cs(Class, "Period", 5, 9),
        cs(Method, "Period::ToString", 7, 7),
        cs(Method, "Period::Span", 8, 8),
    ] {
        ctx.add_node(n);
    }
    let r = uref("c", "year.x", EdgeKind::Calls.into(), "Use.cs", Language::Csharp, 1);
    let rows = [("Add", Some("Year::Add")), ("ToString", None), ("Span", Some("Period::Span"))];
    for (method, expected) in rows {
        let got = capitalized_receiver_strategy("year", method, &r, &ctx, &ExactNameMemo::default()).map(|m| m.target_node_id);
        assert_eq!(got.as_deref(), expected, "{method}");
    }
}

#[test]
fn zut_a_kotlin_extension_the_file_cannot_see_moves_on_to_the_next_class() {
    // name-matcher.ts:25280: `p`'s extension `fun Modes.hidden()` needs an import of its own from package `c`;
    // without one the loop takes `r`'s member.
    use ::shared::NodeKind::{Class, Method};
    let mut ctx = ::resolve_base::context::MemoryContext::default();
    ctx.add_file("p/Modes.kt", "package p\nclass Modes\nfun Modes.hidden() = 1\n");
    ctx.add_file("r/Modes.kt", "package r\nclass Modes {\n  fun hidden() = 2\n}\n");
    ctx.add_file("c/Use.kt", "package c\n");
    ctx.add_file("c/Imp.kt", "package c\nimport p.hidden\n");
    for (id, kind, name, qn, file, start, end) in [
        ("pModes", Class, "Modes", "p::Modes", "p/Modes.kt", 2, 2),
        ("pHidden", Method, "hidden", "Modes::hidden", "p/Modes.kt", 3, 3),
        ("rModes", Class, "Modes", "r::Modes", "r/Modes.kt", 2, 4),
        ("rHidden", Method, "hidden", "r::Modes::hidden", "r/Modes.kt", 3, 3),
    ] {
        let mut n = ::resolve_base::test_support::node(id, kind, name, qn, file, Language::Kotlin, start);
        n.end_line = end;
        ctx.add_node(n);
    }
    for (from, expected) in [("c/Use.kt", "rHidden"), ("c/Imp.kt", "pHidden")] {
        let r = uref("c", "modes.hidden", EdgeKind::Calls.into(), from, Language::Kotlin, 2);
        let m = capitalized_receiver_strategy("modes", "hidden", &r, &ctx, &ExactNameMemo::default()).expect("resolved");
        assert_eq!((m.target_node_id.as_str(), m.confidence), (expected, 0.8), "{from}");
    }
}

/// Fork name-matcher.ts:25254-25258: of two Ruby `Request` classes, the one Ruby's constant lookup finds from the
/// call (`HTTParty::Request` inside `HTTParty::Logger::CurlFormatter`) comes before the one indexed first; from
/// outside `HTTParty` the lookup finds neither, and the first indexed stays first.
#[test]
fn zut_a_ruby_receiver_takes_the_class_constant_lookup_finds() {
    use crate::name_match::ruby_scope::ruby_fixture::ruby_node;
    use ::shared::NodeKind::{Class, Method, Module};
    let mut ctx = ::resolve_base::context::MemoryContext::default();
    let (other, own, logger) = ("lib/other/request.rb", "lib/httparty/request.rb", "lib/httparty/logger/curl.rb");
    ctx.add_file(other, "module Other\n  class Request\n    def raw_body; end\n  end\nend\n");
    ctx.add_file(own, "module HTTParty\n  class Request\n    def raw_body; end\n  end\nend\n");
    ctx.add_file(
        logger,
        "module HTTParty\n  module Logger\n    class CurlFormatter\n      def log_request\n        request.raw_body\n      end\n    end\n  end\nend\n",
    );
    for n in [
        ruby_node("other", Module, "Other", other, (1, 5), false),
        ruby_node("other-request", Class, "Other::Request", other, (2, 4), false),
        ruby_node("other-raw", Method, "Other::Request::raw_body", other, (3, 3), false),
        ruby_node("httparty", Module, "HTTParty", own, (1, 5), false),
        ruby_node("own-request", Class, "HTTParty::Request", own, (2, 4), false),
        ruby_node("own-raw", Method, "HTTParty::Request::raw_body", own, (3, 3), false),
        ruby_node("httparty-2", Module, "HTTParty", logger, (1, 9), false),
        ruby_node("logger", Module, "HTTParty::Logger", logger, (2, 8), false),
        ruby_node("curl", Class, "HTTParty::Logger::CurlFormatter", logger, (3, 7), false),
        ruby_node("log-request", Method, "HTTParty::Logger::CurlFormatter::log_request", logger, (4, 6), false),
    ] {
        ctx.add_node(n);
    }
    for (file, line, expected) in [(logger, 5, "own-raw"), ("lib/top.rb", 1, "other-raw")] {
        let r = uref("c", "request.raw_body", EdgeKind::Calls.into(), file, Language::Ruby, line);
        let m = capitalized_receiver_strategy("request", "raw_body", &r, &ctx, &ExactNameMemo::default()).expect("resolved");
        assert_eq!((m.target_node_id.as_str(), m.confidence), (expected, 0.8), "{file}");
    }
}
