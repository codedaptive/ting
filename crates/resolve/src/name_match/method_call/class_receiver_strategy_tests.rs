// codechi:test rit
//! A call through a class named like its receiver.

use crate::name_match::ExactNameMemo;
use super::class_receiver_strategy::class_receiver_strategy;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::context::ResolutionContext;
use crate::test_support::swift_project;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::ResolvedBy;
use ::shared::EdgeKind;
use ::shared::Language;

fn project() -> MemoryContext {
    swift_project(&[
        (
            "Sources/A/Base.swift",
            "class Base {\n    func check() {}\n}\n",
        ),
        (
            "Sources/A/Logger.swift",
            "class Logger: Base {\n    func log() {}\n}\n",
        ),
        (
            "Sources/B/Logger.swift",
            "class Logger {\n    func log() {}\n}\n",
        ),
    ])
}

fn reached(ctx: &MemoryContext, receiver: &str, method: &str, file: &str) -> Option<(String, f64)> {
    let r = uref("c", "x", EdgeKind::Calls.into(), file, Language::Swift, 1);
    let m = class_receiver_strategy(receiver, method, &r, ctx, &ExactNameMemo::default())?;
    assert_eq!(m.resolved_by, ResolvedBy::QualifiedName);
    let n = ctx.get_node_by_id(&m.target_node_id)?;
    Some((
        format!("{}@{}", n.qualified_name, n.file_path),
        m.confidence,
    ))
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn the_call_sites_files_class_first() {
    let ctx = project();
    assert_eq!(
        reached(&ctx, "Logger", "log", "Sources/B/Logger.swift"),
        Some(("Logger::log@Sources/B/Logger.swift".into(), 0.85))
    );
    assert_eq!(
        reached(&ctx, "Logger", "log", "Sources/C/Use.swift"),
        Some(("Logger::log@Sources/A/Logger.swift".into(), 0.85))
    );
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn an_inherited_method_through_the_class() {
    let ctx = project();
    assert_eq!(
        reached(&ctx, "Logger", "check", "Sources/C/Use.swift"),
        Some(("Base::check@Sources/A/Base.swift".into(), 0.85))
    );
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn no_class_of_the_name_or_no_such_method() {
    let ctx = project();
    assert_eq!(reached(&ctx, "logger", "log", "Sources/C/Use.swift"), None);
    assert_eq!(reached(&ctx, "Logger", "gone", "Sources/C/Use.swift"), None);
}

fn php(kind: ::shared::NodeKind, qn: &str, file: &str, start: u32, end: u32) -> ::shared::Node {
    let name = qn.rsplit("::").next().unwrap_or(qn);
    let mut n = ::resolve_base::test_support::node(qn, kind, name, qn, file, Language::Php, start);
    n.end_line = end;
    n
}

/// Two `Mailer`s, the vendor's indexed first; a Laravel facade `Pay` for `Payments`; and a test suite's `FakeMailer`,
/// whose `send` only its parent declares.
fn php_project() -> MemoryContext {
    use ::shared::NodeKind::{Class, Method};
    let mut ctx = MemoryContext::default();
    let files = [
        ("lib/Mailer.php", "<?php\nnamespace Vendor\\Lib;\nclass Mailer {\n    function send() {}\n}\n"),
        ("src/Mail/Mailer.php", "<?php\nnamespace App\\Mail;\nclass Mailer {\n    function send() {}\n}\n"),
        ("src/Http/Controller.php", "<?php\nnamespace App\\Http;\nuse App\\Mail\\Mailer;\nMailer::send();\n"),
        ("src/Facades/Pay.php", "<?php\nnamespace App\\Facades;\nuse Illuminate\\Support\\Facades\\Facade;\nuse App\\Services\\Payments;\nclass Pay extends Facade {\n    protected static function getFacadeAccessor() {\n        return Payments::class;\n    }\n}\n"),
        ("src/Services/Payments.php", "<?php\nnamespace App\\Services;\nclass Payments {\n    function charge() {}\n}\n"),
        ("src/Mail/BaseMailer.php", "<?php\nnamespace App\\Mail;\nclass BaseMailer {\n    function queue() {}\n}\n"),
        ("tests/FakeMailer.php", "<?php\nnamespace App\\Mail;\nclass FakeMailer extends BaseMailer {\n}\n"),
    ];
    for (path, text) in files {
        ctx.add_file(path, text);
    }
    for n in [
        php(Class, "Vendor\\Lib::Mailer", "lib/Mailer.php", 3, 5),
        php(Method, "Vendor\\Lib::Mailer::send", "lib/Mailer.php", 4, 4),
        php(Class, "App\\Mail::Mailer", "src/Mail/Mailer.php", 3, 5),
        php(Method, "App\\Mail::Mailer::send", "src/Mail/Mailer.php", 4, 4),
        php(Class, "App\\Facades::Pay", "src/Facades/Pay.php", 5, 9),
        php(Method, "App\\Facades::Pay::getFacadeAccessor", "src/Facades/Pay.php", 6, 8),
        php(Class, "App\\Services::Payments", "src/Services/Payments.php", 3, 5),
        php(Method, "App\\Services::Payments::charge", "src/Services/Payments.php", 4, 4),
        php(Class, "App\\Mail::BaseMailer", "src/Mail/BaseMailer.php", 3, 5),
        php(Method, "App\\Mail::BaseMailer::queue", "src/Mail/BaseMailer.php", 4, 4),
        php(Class, "App\\Mail::FakeMailer", "tests/FakeMailer.php", 3, 4),
    ] {
        ctx.add_node(n);
    }
    ctx
}

/// Fork name-matcher.ts:25124-25127, 25165-25166, 25170: the class the file names first, a facade's target's method,
/// and no supertype's method after the loop. Each row: receiver, method, and the method reached with its confidence.
#[test]
fn a_php_class_the_file_names_or_a_facade_and_no_inherited_guess() {
    let ctx = php_project();
    let r = uref("c", "send", EdgeKind::Calls.into(), "src/Http/Controller.php", Language::Php, 4);
    let rows = [
        ("Mailer", "send", Some(("App\\Mail::Mailer::send", 0.85))),
        ("Pay", "charge", Some(("App\\Services::Payments::charge", 0.85))),
        ("Pay", "refund", None),
        // `reachable_classes`'s test-path filter drops `tests/FakeMailer.php`: production code never names a test-path
        // class. PHP takes nothing from supertypes after the loop, so its parent's `queue` is not guessed either.
        ("FakeMailer", "queue", None),
    ];
    for (receiver, method, expected) in rows {
        let m = class_receiver_strategy(receiver, method, &r, &ctx, &ExactNameMemo::default());
        if let Some(m) = &m {
            assert_eq!(m.resolved_by, ResolvedBy::QualifiedName, "{receiver}::{method}");
        }
        let got = m.map(|m| (m.target_node_id, m.confidence));
        assert_eq!(got, expected.map(|(id, c)| (id.to_string(), c)), "{receiver}::{method}");
    }
}

fn cs(kind: ::shared::NodeKind, qn: &str, file: &str, start: u32, end: u32) -> ::shared::Node {
    let name = qn.rsplit("::").next().unwrap_or(qn);
    let mut n = ::resolve_base::test_support::node(qn, kind, name, qn, file, Language::Csharp, start);
    n.end_line = end;
    n
}

/// Two C# `Some` classes, `Perf`'s indexed first, each with its own `Event` and a base declaring `Inherited`, in
/// files under `dir`; the caller's file uses `Lib.Support`.
fn csharp_project(dir: &str) -> MemoryContext {
    use ::shared::NodeKind::{Class, Method};
    let mut ctx = MemoryContext::default();
    ctx.add_file("App/Run.cs", "using Lib.Support;\nnamespace App\n{\n}\n");
    let mut nodes = Vec::new();
    for (ns, base) in [("Perf", "PerfBase"), ("Lib.Support", "SupportBase")] {
        let file = format!("{dir}/{base}.cs");
        let text = format!("namespace {ns}\n{{\n    class Some : {base}\n    {{\n        public void Event() {{ }}\n    }}\n    class {base}\n    {{\n        public void Inherited() {{ }}\n    }}\n}}\n");
        ctx.add_file(&file, &text);
        nodes.extend([
            cs(Class, &format!("{ns}::Some"), &file, 3, 6),
            cs(Method, &format!("{ns}::Some::Event"), &file, 5, 5),
            cs(Class, &format!("{ns}::{base}"), &file, 7, 10),
            cs(Method, &format!("{ns}::{base}::Inherited"), &file, 9, 9),
        ]);
    }
    for n in nodes {
        ctx.add_node(n);
    }
    ctx
}

/// Fork name-matcher.ts:25115-25119, :25172: the `Some` the caller's namespaces see comes first, in the loop and in
/// the supertypes' fallback after it (the classes under `tests/` being ones production code never names). Each row:
/// the classes' folder, the method, and the method reached with its confidence.
#[test]
fn a_csharp_class_the_namespaces_see_first() {
    let r = uref("c", "Some.x", EdgeKind::Calls.into(), "App/Run.cs", Language::Csharp, 3);
    let rows = [
        ("src", "Event", Some(("Lib.Support::Some::Event", 0.85))),
        ("tests", "Inherited", Some(("Lib.Support::SupportBase::Inherited", 0.8))),
    ];
    for (dir, method, expected) in rows {
        let got = class_receiver_strategy("Some", method, &r, &csharp_project(dir), &ExactNameMemo::default()).map(|m| (m.target_node_id, m.confidence));
        assert_eq!(got, expected.map(|(id, c)| (id.to_string(), c)), "{dir}: {method}");
    }
}

/// `p`'s class `Modes` with the extension `fun Modes.hidden()` beside it, indexed first; `r`'s class `Modes` with a
/// member `hidden`; a calling file that imports neither and one that imports `p.hidden`.
fn kotlin_modes() -> MemoryContext {
    use ::shared::NodeKind::{Class, Method};
    let mut ctx = MemoryContext::default();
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
    ctx
}

#[test]
fn zut_a_kotlin_extension_the_file_cannot_see_moves_on_to_the_next_class() {
    // name-matcher.ts:25155-25157: `p`'s extension needs an import of its own from package `c`; without one the
    // loop takes `r`'s member.
    let ctx = kotlin_modes();
    for (from, expected) in [("c/Use.kt", "rHidden"), ("c/Imp.kt", "pHidden")] {
        let r = uref("c", "Modes.hidden", EdgeKind::Calls.into(), from, Language::Kotlin, 2);
        let m = class_receiver_strategy("Modes", "hidden", &r, &ctx, &ExactNameMemo::default()).expect("resolved");
        assert_eq!((m.target_node_id.as_str(), m.confidence), (expected, 0.85), "{from}");
    }
}

/// Fork name-matcher.ts:25151-25153, :25170: a Ruby call on a class takes its class method (`def self.make` before
/// `def make`; what the class extends, or a `ClassMethods` module of one it includes), 0.85, and nothing else.
#[test]
fn zut_a_ruby_call_on_a_class_takes_its_class_method() {
    use crate::name_match::ruby_scope::ruby_fixture::{ruby_node, ruby_project};
    use ::shared::NodeKind;
    let mut ctx = ruby_project();
    let w = "lib/gadget.rb";
    ctx.add_file(w, "class Gadget\n  def make; end\n  def self.make; end\nend\n");
    ctx.add_node(ruby_node("gadget", NodeKind::Class, "Gadget", w, (1, 4), false));
    ctx.add_node(ruby_node("gadget-make", NodeKind::Method, "Gadget::make", w, (2, 2), false));
    ctx.add_node(ruby_node("gadget-self-make", NodeKind::Method, "Gadget::make", w, (3, 3), true));
    for (receiver, method, expected) in [
        ("Gadget", "make", Some("gadget-self-make")),
        ("Widget", "make", Some("loud-make")),
        ("Widget", "find", Some("finder-find")),
        ("Widget", "gone", None),
    ] {
        let r = uref("c", &format!("{receiver}.{method}"), EdgeKind::Calls.into(), "lib/base.rb", Language::Ruby, 21);
        let found = class_receiver_strategy(receiver, method, &r, &ctx, &ExactNameMemo::default()).map(|m| (m.target_node_id, m.confidence));
        assert_eq!(found, expected.map(|id| (id.to_string(), 0.85)), "{receiver}.{method}");
    }
}
