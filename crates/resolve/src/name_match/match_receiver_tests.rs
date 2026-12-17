// codechi:test rit
//! Receiver dispatch and Python local type evidence.

use super::match_receiver::match_receiver;
use super::match_class_method;
use super::match_reference;
use super::ExactNameMemo;
use crate::rust::RustMemo;
use crate::driver::go::GoMemo;
use crate::swift::type_visibility::SwiftMemo;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::resolve_base::types::{ResolvedBy, UnresolvedRef};
use ::shared::{EdgeKind, Language, NodeKind};

fn fixture(source: &str, reference: &str, language: Language, line: u32) -> (MemoryContext, UnresolvedRef) {
    let mut ctx = MemoryContext::default();
    ctx.add_file("use.py", source);
    let mut caller = node("caller", NodeKind::Function, "run", "run", "use.py", language, 1);
    caller.end_line = line;
    ctx.add_node(caller);
    let r = uref("caller", reference, EdgeKind::Calls.into(), "use.py", language, line);
    (ctx, r)
}

fn class(ctx: &mut MemoryContext, name: &str, language: Language) {
    let mut cls = node(name, NodeKind::Class, name, name, "defs.py", language, 1);
    cls.end_line = 2;
    ctx.add_node(cls);
}

fn method(ctx: &mut MemoryContext, owner: &str, name: &str, language: Language) {
    let mut method = node(&format!("{owner}::{name}"), NodeKind::Method, name, &format!("{owner}::{name}"), "defs.py", language, 2);
    method.end_line = 2;
    ctx.add_node(method);
}

fn answer(ctx: &MemoryContext, r: &UnresolvedRef) -> Option<(String, ResolvedBy, f64)> {
    match_receiver(r, ctx, &ExactNameMemo::default(), &SwiftMemo::default(), None, &JsImportResolver::new(), &GoMemo::default()).map(|m| (m.target_node_id, m.resolved_by, m.confidence))
}

// Fork name-matcher.ts:24834: a typed receiver resolves its method as an instance edge.
#[test]
fn zut_python_match_receiver_constructor_method() {
    let (mut ctx, r) = fixture("def run():\n    with lock:\n        kit = QueueKit(tmp)\n        kit.send()", "kit.send", Language::Python, 4);
    class(&mut ctx, "QueueKit", Language::Python);
    method(&mut ctx, "QueueKit", "send", Language::Python);
    assert_eq!(answer(&ctx, &r), Some(("QueueKit::send".into(), ResolvedBy::InstanceMethod, 0.9)));
}

// Fork name-matcher.ts:24834: JS typed receiver dispatch is unchanged.
#[test]
fn zut_python_match_receiver_preserves_js_dispatch() {
    let (mut ctx, r) = fixture("const kit = new QueueKit();\nkit.send();", "kit.send", Language::Javascript, 2);
    class(&mut ctx, "QueueKit", Language::Javascript);
    method(&mut ctx, "QueueKit", "send", Language::Javascript);
    assert_eq!(answer(&ctx, &r), Some(("QueueKit::send".into(), ResolvedBy::InstanceMethod, 0.9)));
}

// Fork name-matcher.ts:25082-25086: an object-literal holder with the member answers; one without it leaves the call
// to the class step.
#[test]
fn zut_js_match_receiver_tries_the_object_literal_holder() {
    for (member, source, expected) in [
        ("send", "const api = { send() {} };\napi.send();", ("send", ResolvedBy::InstanceMethod, 0.85)),
        ("other", "const api = { other() {} };\napi.send();", ("api::send", ResolvedBy::QualifiedName, 0.85)),
    ] {
        let (mut ctx, r) = fixture(source, "api.send", Language::Javascript, 2);
        let mut holder = node("api", NodeKind::Constant, "api", "api", "use.py", Language::Javascript, 1);
        (holder.end_line, holder.start_column, holder.end_column) = (1, 6, source.find(';').unwrap_or(0) as u32);
        let mut function = node(member, NodeKind::Function, member, &format!("api::{member}"), "use.py", Language::Javascript, 1);
        (function.end_line, function.start_column, function.end_column) = (1, 14, 23);
        ctx.add_node(holder);
        ctx.add_node(function);
        class(&mut ctx, "api", Language::Javascript);
        method(&mut ctx, "api", "send", Language::Javascript);
        assert_eq!(answer(&ctx, &r), Some((expected.0.into(), expected.1, expected.2)), "{source}");
    }
}

// Fork name-matcher.ts:15396, :25082-25086: ArkTS and the Vue and Svelte script blocks reach a same-file
// object-literal holder's member (0.85, instance-method); :24479: a Vue call on a browser host object the file never
// binds takes no receiver match, though a class `window` declares `open`.
#[test]
fn zut_object_literal_languages_reach_the_holder_member() {
    let holder_source = "const api = { call() {} };\napi.call();";
    let rows: [(Language, &str, &str, Option<(&str, ResolvedBy, f64)>); 4] = [
        (Language::Vue, holder_source, "api.call", Some(("call", ResolvedBy::InstanceMethod, 0.85))),
        (Language::Svelte, holder_source, "api.call", Some(("call", ResolvedBy::InstanceMethod, 0.85))),
        (Language::Arkts, holder_source, "api.call", Some(("call", ResolvedBy::InstanceMethod, 0.85))),
        (Language::Vue, "function run() {}\nwindow.open('x');", "window.open", None),
    ];
    for (language, source, reference, want) in rows {
        let (mut ctx, r) = fixture(source, reference, language, 2);
        let mut holder = node("api", NodeKind::Constant, "api", "api", "use.py", language, 1);
        (holder.end_line, holder.start_column, holder.end_column) = (1, 6, 25);
        let mut function = node("call", NodeKind::Function, "call", "api::call", "use.py", language, 1);
        (function.end_line, function.start_column, function.end_column) = (1, 14, 23);
        ctx.add_node(holder);
        ctx.add_node(function);
        class(&mut ctx, "window", language);
        method(&mut ctx, "window", "open", language);
        let want = want.map(|(id, by, confidence)| (id.to_string(), by, confidence));
        assert_eq!(answer(&ctx, &r), want, "{language:?} {reference}");
    }
}

// Fork name-matcher.ts:25106-25546: a VB.NET dotted call `match_vb_typed_call` leaves open (a local whose type the
// source does not show) takes the receiver-name guesses: `permissionEngine` names the class `PermissionEngine` (0.8,
// instance-method), and a lone `ToString` is a standard method name, no guess.
#[test]
fn zut_vbnet_undecided_call_takes_the_receiver_name_guesses() {
    let rows: [(&str, &str, &str, &str, Option<(&str, ResolvedBy, f64)>); 2] = [
        ("permissionEngine", "Check", "PermissionEngine", "Check", Some(("PermissionEngine::Check", ResolvedBy::InstanceMethod, 0.8))),
        ("x", "ToString", "Foo", "ToString", None),
    ];
    for (receiver, called, owner, declared, want) in rows {
        let source = format!("Module App\n    Sub Run()\n        Dim {receiver} = MakeIt()\n        {receiver}.{called}()\n    End Sub\nEnd Module\n");
        let reference = format!("{receiver}.{called}");
        let (mut ctx, r) = integration::guess_case("App.vb", &source, &reference, Language::Vbnet, 2, 4);
        let owner_source = format!("Public Class {owner}\n    Public Sub {declared}()\n    End Sub\nEnd Class\n");
        integration::guess_owner(&mut ctx, &format!("{owner}.vb"), &owner_source, owner, declared, Language::Vbnet, 1, 2, 4);
        let want = want.map(|(id, by, confidence)| (id.to_string(), by, confidence));
        assert_eq!(answer(&ctx, &r), want, "{reference}");
    }
}

// Fork name-matcher.ts:1186-1188,1266-1306: an imported module's unknown production write leaves class fallback open.
#[test]
fn zut_python_global_unknown_external_write_leaves_class_fallback() {
    let (mut ctx, r) = integration::module_case("class SceneService:\n    def delete(self, x): pass\n_svc = SceneService()\ndef run():\n    _svc.delete(x)\n", 4, 5);
    ctx.add_node(node("svc.py", NodeKind::File, "svc.py", "svc.py", "svc.py", Language::Python, 1));
    ctx.add_file("other.py", "import svc\nsvc._svc = make()\n");
    class(&mut ctx, "_svc", Language::Python);
    method(&mut ctx, "_svc", "delete", Language::Python);
    assert_eq!(match_class_method(&r, &ctx).map(|m| (m.target_node_id, m.resolved_by, m.confidence)), Some(("_svc::delete".into(), ResolvedBy::QualifiedName, 0.85)));
    assert_eq!(answer(&ctx, &r), Some(("_svc::delete".into(), ResolvedBy::QualifiedName, 0.85)));
}

// Fork name-matcher.ts:25446-25537: an open Objective-C receiver can be scored by its final word.
fn untyped_objc_database(other_owner: &str) -> (MemoryContext, UnresolvedRef) {
    let mut ctx = MemoryContext::default();
    ctx.add_file("FMDatabaseQueue.m", "@implementation FMDatabaseQueue\n- (FMDatabase *)database { return nil; }\n- (void)checkpoint:(id)x name:(id)y {\n[self.database checkpoint:x name:y];\n}\n@end\n");
    let mut class = node("queue", NodeKind::Class, "FMDatabaseQueue", "FMDatabaseQueue", "FMDatabaseQueue.m", Language::Objc, 1);
    class.end_line = 6;
    ctx.add_node(class);
    ctx.add_node(node("database-accessor", NodeKind::Method, "database", "FMDatabaseQueue::database", "FMDatabaseQueue.m", Language::Objc, 2));
    let mut caller = node("caller", NodeKind::Method, "checkpoint:name:", "FMDatabaseQueue::checkpoint:name:", "FMDatabaseQueue.m", Language::Objc, 3);
    caller.end_line = 5;
    ctx.add_node(caller);
    ctx.add_node(node("other", NodeKind::Method, "checkpoint:name:", &format!("{other_owner}::checkpoint:name:"), "Other.m", Language::Objc, 1));
    let r = uref("caller", "self.database.checkpoint:name:", EdgeKind::Calls.into(), "FMDatabaseQueue.m", Language::Objc, 4);
    (ctx, r)
}

#[test]
fn zut_untyped_objc_database_method_receiver_uses_word_score() {
    let (ctx, r) = untyped_objc_database("FMDatabase");
    assert_eq!(answer(&ctx, &r), Some(("other".into(), ResolvedBy::InstanceMethod, 0.65)));
}

#[test]
fn zut_untyped_objc_database_unrelated_owner_and_self_candidate_give_no_edge() {
    let (ctx, r) = untyped_objc_database("Widget");
    assert_eq!(answer(&ctx, &r), None);
}

#[test]
fn zut_contract_shared_owner_word_lifts_objc_candidate_over_decoy() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("Reader.m", "- (void)read {\n[database checkpoint:nil name:nil];\n}\n");
    let mut caller = node("caller", NodeKind::Method, "read", "Reader::read", "Reader.m", Language::Objc, 1);
    caller.end_line = 3;
    ctx.add_node(caller);
    ctx.add_node(node("decoy", NodeKind::Method, "checkpoint:name:", "Widget::checkpoint:name:", "Widget.m", Language::Objc, 1));
    ctx.add_node(node("target", NodeKind::Method, "checkpoint:name:", "FMDatabaseStore::checkpoint:name:", "Store.m", Language::Objc, 1));
    let r = uref("caller", "database.checkpoint:name:", EdgeKind::Calls.into(), "Reader.m", Language::Objc, 2);
    assert_eq!(answer(&ctx, &r), Some(("target".into(), ResolvedBy::InstanceMethod, 0.65)));
}

#[test]
fn zut_untyped_objc_protocol_ivar_tie_prefers_earlier_same_file_method() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("FMTokenizers.m", "@implementation FMSimpleTokenizer\n- (void)openTokenizerCursor:(id)x {}\n@end\n@implementation FMStopWordTokenizer\n{\nid<FMTokenizerDelegate> m_baseTokenizer;\n}\n- (void)openTokenizerCursor:(id)x {\n[m_baseTokenizer openTokenizerCursor:x];\n}\n@end\n");
    let mut simple = node("simple", NodeKind::Class, "FMSimpleTokenizer", "FMSimpleTokenizer", "FMTokenizers.m", Language::Objc, 1);
    simple.end_line = 3;
    ctx.add_node(simple);
    ctx.add_node(node("target", NodeKind::Method, "openTokenizerCursor:", "FMSimpleTokenizer::openTokenizerCursor:", "FMTokenizers.m", Language::Objc, 2));
    let mut stop = node("stop", NodeKind::Class, "FMStopWordTokenizer", "FMStopWordTokenizer", "FMTokenizers.m", Language::Objc, 4);
    stop.end_line = 11;
    ctx.add_node(stop);
    let mut caller = node("caller", NodeKind::Method, "openTokenizerCursor:", "FMStopWordTokenizer::openTokenizerCursor:", "FMTokenizers.m", Language::Objc, 8);
    caller.end_line = 10;
    ctx.add_node(caller);
    let r = uref("caller", "m_baseTokenizer.openTokenizerCursor:", EdgeKind::Calls.into(), "FMTokenizers.m", Language::Objc, 9);
    assert_eq!(answer(&ctx, &r), Some(("target".into(), ResolvedBy::InstanceMethod, 0.65)));
}

#[test]
fn zut_untyped_objc_outside_typed_ivar_stops_word_guess() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("Reader.m", "@implementation Reader\n{\nOutsideDatabase *_database;\n}\n- (void)read {\n[_database checkpoint:nil name:nil];\n}\n@end\n");
    let mut class = node("reader", NodeKind::Class, "Reader", "Reader", "Reader.m", Language::Objc, 1);
    class.end_line = 8;
    ctx.add_node(class);
    let mut caller = node("caller", NodeKind::Method, "read", "Reader::read", "Reader.m", Language::Objc, 5);
    caller.end_line = 7;
    ctx.add_node(caller);
    ctx.add_node(node("target", NodeKind::Method, "checkpoint:name:", "FMDatabase::checkpoint:name:", "FMDatabase.m", Language::Objc, 1));
    ctx.add_node(node("decoy", NodeKind::Method, "checkpoint:name:", "Widget::checkpoint:name:", "Widget.m", Language::Objc, 1));
    let r = uref("caller", "_database.checkpoint:name:", EdgeKind::Calls.into(), "Reader.m", Language::Objc, 6);
    assert_eq!(answer(&ctx, &r), None);
}

// Fork name-matcher.ts:25314-25444: a Go receiver nothing declares takes strategy 3's lone method.
#[test]
fn zut_guess_go_simple_receiver_not_chain() {
    let rows: [(&str, Option<(&str, ResolvedBy, f64)>); 1] = [
        ("cn.walk", Some(("node::walk", ResolvedBy::InstanceMethod, 0.7))),
    ];
    for (reference, want) in rows {
        let (mut ctx, r) = integration::guess_case("mux.go", "package chi\nfunc run() {\n\tcn.walk()\n}\n", reference, Language::Go, 2, 3);
        integration::guess_owner(&mut ctx, "tree.go", "package chi\ntype node struct{}\nfunc (n *node) walk() {}\n", "node", "walk", Language::Go, 2, 3, 3);
        let want = want.map(|(id, by, confidence)| (id.to_string(), by, confidence));
        assert_eq!(answer(&ctx, &r), want, "{reference}");
    }
}

// Fork name-matcher.ts:26208, :26235-26253: a Go local named like a standard-library package that holds a project
// value (`isGoProjectLocalCall`) is matched by its declaration, the one method of its package (0.8).
#[test]
fn zut_go_stdlib_named_local_takes_its_declared_value() {
    let source = "package main\n\nfunc newFormatter() *formatter { return nil }\n\nfunc run() {\n\tfmt := newFormatter()\n\tfmt.Println()\n}\n";
    let (mut ctx, mut r) = integration::guess_case("main.go", source, "fmt.Println", Language::Go, 5, 7);
    r.column = 1;
    integration::guess_owner(&mut ctx, "format.go", "package main\ntype formatter struct{}\nfunc (f *formatter) Println() {}\n", "formatter", "Println", Language::Go, 2, 3, 3);
    assert_eq!(answer(&ctx, &r), Some(("formatter::Println".to_string(), ResolvedBy::InstanceMethod, 0.8)));
}

// Fork name-matcher.ts:24400-24402 (a Ruby method may end in `!` or `?`), :24591 with :24834 (a local `x = Foo.new`
// types its receiver, 0.9), :25151-25153 (a call on a class takes `def self.make`, 0.85) and :25409-25444 (the lone
// method of a receiver named after its owner, 0.7).
#[test]
fn zut_ruby_match_receiver_takes_the_typed_step_then_the_strategies() {
    let source = "def run\n  test_server = SSLTestServer.new(1)\n  test_server.start\n  writer.flush!\n  Gadget.make\nend\n";
    let rows: [(&str, u32, Option<(&str, ResolvedBy, f64)>); 3] = [
        ("test_server.start", 3, Some(("SSLTestServer::start", ResolvedBy::InstanceMethod, 0.9))),
        ("writer.flush!", 4, Some(("Writer::flush!", ResolvedBy::InstanceMethod, 0.7))),
        ("Gadget.make", 5, Some(("gadget-self-make", ResolvedBy::QualifiedName, 0.85))),
    ];
    for (reference, line, want) in rows {
        let (mut ctx, r) = fixture(source, reference, Language::Ruby, line);
        class(&mut ctx, "SSLTestServer", Language::Ruby);
        method(&mut ctx, "SSLTestServer", "start", Language::Ruby);
        method(&mut ctx, "Writer", "flush!", Language::Ruby);
        class(&mut ctx, "Gadget", Language::Ruby);
        ctx.add_node(node("gadget-make", NodeKind::Method, "make", "Gadget::make", "defs.py", Language::Ruby, 2));
        let mut class_make = node("gadget-self-make", NodeKind::Method, "make", "Gadget::make", "defs.py", Language::Ruby, 2);
        class_make.is_static = Some(true);
        ctx.add_node(class_make);
        let want = want.map(|(id, by, confidence)| (id.to_string(), by, confidence));
        assert_eq!(answer(&ctx, &r), want, "{reference}");
    }
}

mod integration {
    use super::*;

    fn new_receiver_fixture(language: Language) -> (MemoryContext, UnresolvedRef) {
        let mut ctx = MemoryContext::default();
        ctx.add_file("src/app.js", "import * as m from './m';\nnew m.Logger().info();\n");
        ctx.add_file("src/m.js", "export class Logger { info() {} }\n");
        ctx.add_file("src/decoy.js", "export class Logger { info() {} }\n");
        ctx.add_node(node("caller", NodeKind::Function, "run", "run", "src/app.js", language, 1));
        for (path, cls_id, method_id) in [
            ("src/decoy.js", "decoy-class", "decoy-info"),
            ("src/m.js", "imported-class", "imported-info"),
        ] {
            let mut cls = node(cls_id, NodeKind::Class, "Logger", "Logger", path, language, 1);
            cls.is_exported = Some(true);
            ctx.add_node(cls);
            ctx.add_node(node(method_id, NodeKind::Method, "info", "Logger::info", path, language, 1));
        }
        let r = uref("caller", "new m.Logger().info", EdgeKind::Calls.into(), "src/app.js", language, 2);
        (ctx, r)
    }

    macro_rules! new_receiver_language_test {
        ($name:ident, $language:expr) => {
            // Fork name-matcher.ts:31200-31210,32915-32926: a new receiver uses the imported class.
            #[test]
            fn $name() {
                let (ctx, r) = new_receiver_fixture($language);
                assert_eq!(answer(&ctx, &r), Some(("imported-info".into(), ResolvedBy::InstanceMethod, 0.9)));
            }
        };
    }

    new_receiver_language_test!(zit_new_receiver_javascript_imported_class, Language::Javascript);
    new_receiver_language_test!(zit_new_receiver_typescript_imported_class, Language::Typescript);
    new_receiver_language_test!(zit_new_receiver_tsx_imported_class, Language::Tsx);
    new_receiver_language_test!(zit_new_receiver_jsx_imported_class, Language::Jsx);

    // Fork name-matcher.ts:32915-32924: Python has its own factory-chain path; the port's new-receiver wiring is JS-only.
    #[test]
    fn zit_new_receiver_python_is_not_dispatched_as_javascript() {
        let (ctx, r) = new_receiver_fixture(Language::Python);
        assert_eq!(answer(&ctx, &r), None);
    }

    // Fork name-matcher.ts:31165,31200-31203,32925-32926: a gate hit with an invalid shape returns no receiver.
    #[test]
    fn zit_new_receiver_invalid_shape_stops_class_fallback() {
        let (mut ctx, r) = fixture("new a(b)().c();", "new a(b)().c", Language::Javascript, 1);
        class(&mut ctx, "a", Language::Javascript);
        method(&mut ctx, "a", "c", Language::Javascript);
        assert_eq!(answer(&ctx, &r), None);
    }

    // Fork name-matcher.ts:31200-31210,32925-32926: another class's method cannot satisfy a missing receiver class.
    #[test]
    fn zit_new_receiver_missing_class_does_not_bind_other_method() {
        let (mut ctx, r) = fixture("new Missing().info();", "new Missing().info", Language::Javascript, 1);
        class(&mut ctx, "Other", Language::Javascript);
        method(&mut ctx, "Other", "info", Language::Javascript);
        assert_eq!(answer(&ctx, &r), None);
    }

    // Fork name-matcher.ts:24896: an undeclared inferred type stops the receiver fallback.
    #[test]
    fn zit_python_match_receiver_undeclared_type_stops_fallback() {
        let (mut ctx, r) = fixture("def run():\n    p = Path(x)\n    p.exists()", "p.exists", Language::Python, 3);
        class(&mut ctx, "p", Language::Python);
        method(&mut ctx, "p", "exists", Language::Python);
        assert_eq!(super::match_class_method(&r, &ctx).map(|m| m.target_node_id), Some("p::exists".into()));
        assert_eq!(answer(&ctx, &r), None);
    }

    // Fork name-matcher.ts:24834,24896: a project type lacking the method leaves class fallback open.
    #[test]
    fn zit_python_match_receiver_declared_type_without_method_falls_back() {
        let (mut ctx, r) = fixture("def run():\n    kit = QueueKit(tmp)\n    kit.missing()", "kit.missing", Language::Python, 3);
        class(&mut ctx, "QueueKit", Language::Python);
        class(&mut ctx, "kit", Language::Python);
        method(&mut ctx, "kit", "missing", Language::Python);
        assert_eq!(answer(&ctx, &r), Some(("kit::missing".into(), ResolvedBy::QualifiedName, 0.85)));
    }

    // Fork name-matcher.ts:24503,24985: dotted Python attribute receivers are not the local typed step.
    #[test]
    fn zit_python_match_receiver_dotted_attribute_stays_open() {
        let (mut ctx, r) = fixture("def run():\n        self.h = Handler()\n        self.h.execute()", "self.h.execute", Language::Python, 3);
        class(&mut ctx, "Handler", Language::Python);
        method(&mut ctx, "Handler", "execute", Language::Python);
        let got = answer(&ctx, &r);
        assert_ne!(got, Some(("Handler::execute".into(), ResolvedBy::InstanceMethod, 0.9)));
        assert_eq!(got, None);
    }

    pub(super) fn module_case(source: &str, caller_line: u32, call_line: u32) -> (MemoryContext, UnresolvedRef) {
        let mut ctx = MemoryContext::default();
        ctx.add_file("svc.py", source);
        let mut cls = node("SceneService", NodeKind::Class, "SceneService", "SceneService", "svc.py", Language::Python, 1);
        cls.end_line = 2;
        ctx.add_node(cls);
        let mut delete = node("SceneService::delete", NodeKind::Method, "delete", "SceneService::delete", "svc.py", Language::Python, 2);
        delete.end_line = 2;
        ctx.add_node(delete);
        ctx.add_node(node("global", NodeKind::Variable, "_svc", "_svc", "svc.py", Language::Python, 3));
        let mut caller = node("caller", NodeKind::Function, "run", "run", "svc.py", Language::Python, caller_line);
        caller.end_line = call_line;
        ctx.add_node(caller);
        let r = uref("caller", "_svc.delete", EdgeKind::Calls.into(), "svc.py", Language::Python, call_line);
        (ctx, r)
    }

    // Fork name-matcher.ts:1387,24653-24656: a typed module global identifies its method.
    #[test]
    fn zit_python_global_constructor_resolves_method() {
        let (ctx, r) = module_case("class SceneService:\n    def delete(self, x): pass\n_svc = SceneService()\ndef run():\n    _svc.delete(x)\n", 4, 5);
        assert_eq!(answer(&ctx, &r), Some(("SceneService::delete".into(), ResolvedBy::InstanceMethod, 0.9)));
    }

    // Fork name-matcher.ts:1092-1109,1145-1165: explicit global writes supply the type.
    #[test]
    fn zit_python_global_function_assignment_resolves_method() {
        let (mut ctx, r) = module_case("class SceneService:\n    def delete(self, x): pass\n_svc = None\ndef setup():\n    global _svc\n    _svc = SceneService()\ndef run():\n    _svc.delete(x)\n", 7, 8);
        let mut setup = node("setup", NodeKind::Function, "setup", "setup", "svc.py", Language::Python, 4);
        setup.end_line = 6;
        ctx.add_node(setup);
        assert_eq!(answer(&ctx, &r), Some(("SceneService::delete".into(), ResolvedBy::InstanceMethod, 0.9)));
    }

    // Fork name-matcher.ts:695-712,24588-24639: a local constructor wins over the global.
    #[test]
    fn zit_python_local_constructor_wins_over_global() {
        let (mut ctx, r) = module_case("class SceneService:\n    def delete(self, x): pass\n_svc = SceneService()\ndef run():\n    _svc = Other()\n    _svc.delete(x)\n", 4, 6);
        class(&mut ctx, "Other", Language::Python);
        method(&mut ctx, "Other", "delete", Language::Python);
        assert_eq!(answer(&ctx, &r), Some(("Other::delete".into(), ResolvedBy::InstanceMethod, 0.9)));
    }

    // Fork name-matcher.ts:695-712,24653-24656,25314-25444: strategy 3 guesses after parameter shadowing.
    #[test]
    fn zit_python_global_shadowed_by_parameter() {
        let (ctx, r) = module_case("class SceneService:\n    def delete(self, x): pass\n_svc = SceneService()\ndef run(_svc):\n    _svc.delete(x)\n", 4, 5);
        assert_eq!(answer(&ctx, &r), Some(("SceneService::delete".into(), ResolvedBy::InstanceMethod, 0.7)));
    }

    // Fork name-matcher.ts:1408,24653-24656,25314-25444: strategy 3 guesses when the candidate lacks the member.
    #[test]
    fn zit_python_global_candidate_without_method_guesses() {
        let (mut ctx, r) = module_case("class SceneService:\n    def delete(self, x): pass\n_svc = SceneService()\ndef setup():\n    global _svc\n    _svc = Other()\ndef run():\n    _svc.delete(x)\nclass Other:\n    pass\n", 7, 8);
        let mut setup = node("setup", NodeKind::Function, "setup", "setup", "svc.py", Language::Python, 4);
        setup.end_line = 6;
        ctx.add_node(setup);
        let mut other = node("Other", NodeKind::Class, "Other", "Other", "svc.py", Language::Python, 9);
        other.end_line = 10;
        ctx.add_node(other);
        assert_eq!(answer(&ctx, &r), Some(("SceneService::delete".into(), ResolvedBy::InstanceMethod, 0.7)));
    }

    // Fork name-matcher.ts:1412-1413,24653-24656,25314-25444: strategy 3 guesses after the property is rejected.
    #[test]
    fn zit_python_global_property_guesses() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("svc.py", "class SceneService:\n    @property\n    def delete(self): pass\n_svc = SceneService()\ndef run():\n    _svc.delete(x)\n");
        let mut cls = node("SceneService", NodeKind::Class, "SceneService", "SceneService", "svc.py", Language::Python, 1);
        cls.end_line = 3;
        ctx.add_node(cls);
        let mut delete = node("SceneService::delete", NodeKind::Method, "delete", "SceneService::delete", "svc.py", Language::Python, 3);
        delete.end_line = 3;
        ctx.add_node(delete);
        ctx.add_node(node("global", NodeKind::Variable, "_svc", "_svc", "svc.py", Language::Python, 4));
        let mut caller = node("caller", NodeKind::Function, "run", "run", "svc.py", Language::Python, 5);
        caller.end_line = 6;
        ctx.add_node(caller);
        let r = uref("caller", "_svc.delete", EdgeKind::Calls.into(), "svc.py", Language::Python, 6);
        assert_eq!(answer(&ctx, &r), Some(("SceneService::delete".into(), ResolvedBy::InstanceMethod, 0.7)));
    }

    fn outside_case() -> (MemoryContext, UnresolvedRef) {
        let mut ctx = MemoryContext::default();
        ctx.add_file("use.py", "import subprocess\ndef run():\n    subprocess.run(x)\n");
        let mut caller = node("caller", NodeKind::Function, "run", "run", "use.py", Language::Python, 2);
        caller.end_line = 3;
        ctx.add_node(caller);
        let r = uref("caller", "subprocess.run", EdgeKind::Calls.into(), "use.py", Language::Python, 3);
        (ctx, r)
    }

    // Fork name-matcher.ts:24648,4951-4975: external module imports suppress receiver fallback.
    #[test]
    fn zit_python_outside_module_stops_class_fallback() {
        let (mut ctx, r) = outside_case();
        class(&mut ctx, "subprocess", Language::Python);
        method(&mut ctx, "subprocess", "run", Language::Python);
        assert_eq!(super::match_class_method(&r, &ctx).map(|m| m.target_node_id), Some("subprocess::run".into()));
        assert_eq!(answer(&ctx, &r), None);
    }

    // Fork name-matcher.ts:4918-4941,4961-4975: a project module does not trigger the outside refusal.
    #[test]
    fn zit_python_project_module_keeps_class_fallback() {
        let (mut ctx, r) = outside_case();
        ctx.add_file("subprocess.py", "");
        class(&mut ctx, "subprocess", Language::Python);
        method(&mut ctx, "subprocess", "run", Language::Python);
        assert_eq!(answer(&ctx, &r), Some(("subprocess::run".into(), ResolvedBy::QualifiedName, 0.85)));
    }

    // Fork name-matcher.ts:4743-4774,24639: a reachable fixture types its test parameter.
    #[test]
    fn zit_python_fixture_parameter_resolves_method() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("conftest.py", "@pytest.fixture\ndef runner():\n    return CliRunner()\n");
        let mut f = node("fixture", NodeKind::Function, "runner", "runner", "conftest.py", Language::Python, 2);
        f.end_line = 3;
        ctx.add_node(f);
        ctx.add_file("tests/test_cli.py", "def test_x(runner):\n    runner.invoke(a)\n");
        let mut caller = node("caller", NodeKind::Function, "test_x", "test_x", "tests/test_cli.py", Language::Python, 1);
        caller.end_line = 2;
        ctx.add_node(caller);
        class(&mut ctx, "CliRunner", Language::Python);
        method(&mut ctx, "CliRunner", "invoke", Language::Python);
        let r = uref("caller", "runner.invoke", EdgeKind::Calls.into(), "tests/test_cli.py", Language::Python, 2);
        assert_eq!(answer(&ctx, &r), Some(("CliRunner::invoke".into(), ResolvedBy::InstanceMethod, 0.9)));
    }

    // Fork name-matcher.ts:4964-4967: a module-level rebinding lifts outside-module refusal.
    #[test]
    fn zit_python_outside_module_rebound_at_module_scope() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("use.py", "import subprocess\nsubprocess = Wrapper()\ndef run():\n    subprocess.run(x)\n");
        let mut caller = node("caller", NodeKind::Function, "run", "run", "use.py", Language::Python, 3);
        caller.end_line = 4;
        ctx.add_node(caller);
        class(&mut ctx, "subprocess", Language::Python);
        method(&mut ctx, "subprocess", "run", Language::Python);
        let r = uref("caller", "subprocess.run", EdgeKind::Calls.into(), "use.py", Language::Python, 4);
        assert_eq!(answer(&ctx, &r), Some(("subprocess::run".into(), ResolvedBy::QualifiedName, 0.85)));
    }

    // Fork name-matcher.ts:32932-32937: a no-target receiver does not stop exact-name matching.
    #[test]
    fn zit_python_outside_module_no_target_still_runs_exact_name() {
        let (mut ctx, r) = outside_case();
        class(&mut ctx, "subprocess", Language::Python);
        method(&mut ctx, "subprocess", "run", Language::Python);
        let mut exact = node("exact", NodeKind::Function, "subprocess.run", "unrelated", "defs.py", Language::Python, 4);
        exact.end_line = 4;
        ctx.add_node(exact);
        assert_eq!(answer(&ctx, &r), None);
        let got = match_reference(&r, &ctx, &SwiftMemo::default(), &RustMemo::default(), &ExactNameMemo::default(), &GoMemo::default(), &JsImportResolver::new())
            .map(|m| (m.target_node_id, m.resolved_by, m.confidence));
        assert_eq!(got, Some(("exact".into(), ResolvedBy::ExactMatch, 0.9)));
    }

    fn fixture_case(fixture_path: &str, returned: &str, test_source: &str, call_line: u32) -> (MemoryContext, UnresolvedRef) {
        let mut ctx = MemoryContext::default();
        ctx.add_file(fixture_path, &format!("@pytest.fixture\ndef runner():\n    return {returned}()\n"));
        let mut f = node("fixture", NodeKind::Function, "runner", "runner", fixture_path, Language::Python, 2);
        f.end_line = 3;
        ctx.add_node(f);
        ctx.add_file("tests/test_cli.py", test_source);
        let mut caller = node("caller", NodeKind::Function, "test_x", "test_x", "tests/test_cli.py", Language::Python, 1);
        caller.end_line = call_line;
        ctx.add_node(caller);
        let r = uref("caller", "runner.invoke", EdgeKind::Calls.into(), "tests/test_cli.py", Language::Python, call_line);
        (ctx, r)
    }

    // Fork name-matcher.ts:4743-4774,24896: an undeclared fixture return type stops class fallback.
    #[test]
    fn zit_python_fixture_undeclared_type_stops_class_fallback() {
        let (mut ctx, r) = fixture_case("conftest.py", "Outside", "def test_x(runner):\n    runner.invoke(a)\n", 2);
        class(&mut ctx, "runner", Language::Python);
        method(&mut ctx, "runner", "invoke", Language::Python);
        assert_eq!(super::match_class_method(&r, &ctx).map(|m| m.target_node_id), Some("runner::invoke".into()));
        assert_eq!(answer(&ctx, &r), None);
    }

    // Fork name-matcher.ts:4701-4708,24653-24656,25314-25444: strategy 3 guesses beyond a sibling conftest.
    #[test]
    fn zit_python_fixture_sibling_conftest_guesses() {
        let (mut ctx, r) = fixture_case("sibling/conftest.py", "CliRunner", "def test_x(runner):\n    runner.invoke(a)\n", 2);
        class(&mut ctx, "CliRunner", Language::Python);
        method(&mut ctx, "CliRunner", "invoke", Language::Python);
        assert_eq!(answer(&ctx, &r), Some(("CliRunner::invoke".into(), ResolvedBy::InstanceMethod, 0.7)));
    }

    // Fork name-matcher.ts:24588-24639: local receiver inference runs before fixture inference.
    #[test]
    fn zit_python_local_type_wins_over_fixture() {
        let (mut ctx, r) = fixture_case("conftest.py", "CliRunner", "def test_x(runner):\n    runner = Other()\n    runner.invoke(a)\n", 3);
        class(&mut ctx, "CliRunner", Language::Python);
        method(&mut ctx, "CliRunner", "invoke", Language::Python);
        class(&mut ctx, "Other", Language::Python);
        method(&mut ctx, "Other", "invoke", Language::Python);
        assert_eq!(answer(&ctx, &r), Some(("Other::invoke".into(), ResolvedBy::InstanceMethod, 0.9)));
    }

    pub(super) fn guess_case(path: &str, source: &str, reference: &str, language: Language, start: u32, line: u32) -> (MemoryContext, UnresolvedRef) {
        let mut ctx = MemoryContext::default();
        ctx.add_file(path, source);
        let mut caller = node("caller", NodeKind::Function, "run", "run", path, language, start);
        caller.end_line = line;
        ctx.add_node(caller);
        let r = uref("caller", reference, EdgeKind::Calls.into(), path, language, line);
        (ctx, r)
    }

    pub(super) fn guess_owner(ctx: &mut MemoryContext, path: &str, source: &str, owner: &str, name: &str, language: Language, start: u32, line: u32, end: u32) {
        ctx.add_file(path, source);
        let mut cls = node(owner, NodeKind::Class, owner, owner, path, language, start);
        cls.end_line = end;
        ctx.add_node(cls);
        let id = format!("{owner}::{name}");
        // Each case's method is one line inside its class, as an index records it.
        let mut method = node(&id, NodeKind::Method, name, &id, path, language, line);
        method.end_line = line;
        ctx.add_node(method);
    }

    // Fork name-matcher.ts:25415-25444: a unique JS method is guessed across files.
    #[test]
    fn zit_guess_js_lone_cancel() {
        let (mut ctx, r) = guess_case("app.js", "function render(make) {\n  const topoExpansion = make();\n  topoExpansion.cancel();\n}\n", "topoExpansion.cancel", Language::Javascript, 1, 3);
        guess_owner(&mut ctx, "semantic-zoom.mjs", "export class SemanticExpansionController {\n  cancel() {}\n}\n", "SemanticExpansionController", "cancel", Language::Javascript, 1, 2, 3);
        assert_eq!(answer(&ctx, &r), Some(("SemanticExpansionController::cancel".into(), ResolvedBy::InstanceMethod, 0.7)));
    }

    // Fork name-matcher.ts:25454-25538: receiver words choose among JS methods.
    #[test]
    fn zit_guess_js_scored_update() {
        let (mut ctx, r) = guess_case("app.js", "function frame(make) {\n  const controls = make();\n  controls.update();\n}\n", "controls.update", Language::Javascript, 1, 3);
        guess_owner(&mut ctx, "OrbitControls.js", "export class OrbitControls {\n  update() {}\n}\n", "OrbitControls", "update", Language::Javascript, 1, 2, 3);
        guess_owner(&mut ctx, "mesh.js", "export class Mesh {\n  update() {}\n}\n", "Mesh", "update", Language::Javascript, 1, 2, 3);
        assert_eq!(answer(&ctx, &r), Some(("OrbitControls::update".into(), ResolvedBy::InstanceMethod, 0.65)));
    }

    // Fork name-matcher.ts:25242-25292: the capitalized receiver names its class.
    #[test]
    fn zit_guess_js_capitalized_store() {
        let (mut ctx, r) = guess_case("app.js", "function persist(store) {\n  store.save();\n}\n", "store.save", Language::Javascript, 1, 2);
        guess_owner(&mut ctx, "store.js", "export class Store {\n  save() {}\n}\n", "Store", "save", Language::Javascript, 1, 2, 3);
        guess_owner(&mut ctx, "disk.js", "export class Disk {\n  save() {}\n}\n", "Disk", "save", Language::Javascript, 1, 2, 3);
        assert_eq!(answer(&ctx, &r), Some(("Store::save".into(), ResolvedBy::InstanceMethod, 0.8)));
    }

    // Fork name-matcher.ts:25415-25444: a comprehension's untyped receiver takes the lone method.
    #[test]
    fn zit_guess_python_lone_to_wire() {
        let source = "class ArtifactRef:\n    def to_wire(self):\n        return {}\ndef encode_signal(sig):\n    return [a.to_wire() for a in sig.artifacts]\n";
        let (mut ctx, r) = guess_case("job.py", source, "a.to_wire", Language::Python, 4, 5);
        guess_owner(&mut ctx, "job.py", source, "ArtifactRef", "to_wire", Language::Python, 1, 2, 3);
        assert_eq!(answer(&ctx, &r), Some(("ArtifactRef::to_wire".into(), ResolvedBy::InstanceMethod, 0.7)));
    }

    // Fork name-matcher.ts:25403-25407,25454-25538: a Python chain uses its final receiver word.
    #[test]
    fn zit_guess_python_chain_flush() {
        let (mut ctx, r) = guess_case("app.py", "class App:\n    def stop(self):\n        self.session.flush_all()\n", "self.session.flush_all", Language::Python, 2, 3);
        let source = "class SessionStore:\n    def flush_all(self):\n        pass\nclass CacheStore:\n    def flush_all(self):\n        pass\n";
        guess_owner(&mut ctx, "store.py", source, "SessionStore", "flush_all", Language::Python, 1, 2, 3);
        guess_owner(&mut ctx, "store.py", source, "CacheStore", "flush_all", Language::Python, 4, 5, 6);
        assert_eq!(answer(&ctx, &r), Some(("SessionStore::flush_all".into(), ResolvedBy::InstanceMethod, 0.65)));
    }

    fn sqlite_case() -> (MemoryContext, UnresolvedRef) {
        let (mut ctx, r) = guess_case("bench.py", "import sqlite3\ndef b1(p):\n    conn = sqlite3.connect(p)\n    conn.execute('PRAGMA x')\n", "conn.execute", Language::Python, 2, 4);
        guess_owner(&mut ctx, "handler.py", "class MootMemoryHandler:\n    def execute(self, cmd):\n        pass\n", "MootMemoryHandler", "execute", Language::Python, 1, 2, 3);
        (ctx, r)
    }

    // Fork name-matcher.ts:25415-25444: a fork bug, pinned with the fork's guess.
    #[test]
    fn zit_guess_python_sqlite_execute_fork_bug() {
        let (ctx, r) = sqlite_case();
        assert_eq!(super::super::receiver_type::infer_local_receiver_type("conn", &r, &ctx), None);
        assert_eq!(answer(&ctx, &r), Some(("MootMemoryHandler::execute".into(), ResolvedBy::InstanceMethod, 0.7)));
    }

    // Fork name-matcher.ts:25415-25444; the correct answer is reserved for after parity.
    #[test]
    #[ignore = "fork bug (name-matcher.ts:25415-25444): correct answer, fixed after parity"]
    fn zit_guess_python_sqlite_execute_correct_answer() {
        let (ctx, r) = sqlite_case();
        assert_eq!(answer(&ctx, &r), None);
    }

    // Fork name-matcher.ts:25183-25189: built-in JS methods are not guessed.
    #[test]
    fn zit_decline_js_push() {
        let (mut ctx, r) = guess_case("app.js", "function add(list, x) {\n  list.push(x);\n}\n", "list.push", Language::Javascript, 1, 2);
        guess_owner(&mut ctx, "stack.js", "export class Stack {\n  push(x) {}\n}\n", "Stack", "push", Language::Javascript, 1, 2, 3);
        assert_eq!(answer(&ctx, &r), None);
    }

    // Fork name-matcher.ts:25191-25199,25553-25557: namespace imports are not guessed.
    #[test]
    fn zit_decline_js_zod_namespace() {
        let (mut ctx, r) = guess_case("app.js", "import * as z from 'zod';\nfunction s() {\n  z.string();\n}\n", "z.string", Language::Javascript, 2, 3);
        ctx.add_file("package.json", "{\"dependencies\":{\"zod\":\"*\"}}");
        guess_owner(&mut ctx, "schema.js", "export class Schema {\n  string() {}\n}\n", "Schema", "string", Language::Javascript, 1, 2, 3);
        assert_eq!(answer(&ctx, &r), None);
    }

    // Fork name-matcher.ts:25341-25352,25623-25627: an imported receiver excludes the caller's file.
    #[test]
    fn zit_decline_js_import_binding() {
        let source = "import CameraManager from './ExpoCameraManager';\nexport class CameraView {\n  static isAvailableAsync() {\n    return CameraManager.isAvailableAsync();\n  }\n}\n";
        let (mut ctx, r) = guess_case("CameraView.js", source, "CameraManager.isAvailableAsync", Language::Javascript, 3, 4);
        ctx.add_file("ExpoCameraManager.js", "export default {};\n");
        guess_owner(&mut ctx, "CameraView.js", source, "CameraView", "isAvailableAsync", Language::Javascript, 2, 3, 6);
        assert_eq!(answer(&ctx, &r), None);
    }

    // Fork name-matcher.ts:25415-25416,25569-25578: a local prototype assignment blocks the cross-file guess.
    #[test]
    fn zit_decline_js_prototype_member() {
        let (mut ctx, r) = guess_case("bundle.js", "function Sha256() {}\nSha256.prototype.update = function (d) {};\nfunction hash(buffer, d) {\n  buffer.update(d);\n}\n", "buffer.update", Language::Javascript, 3, 4);
        guess_owner(&mut ctx, "history.js", "export class History {\n  update(d) {}\n}\n", "History", "update", Language::Javascript, 1, 2, 3);
        assert_eq!(answer(&ctx, &r), None);
    }

    // Fork name-matcher.ts:25394-25399,25581-25609: React lifecycle methods are not guesses.
    #[test]
    fn zit_decline_js_react_render() {
        let (mut ctx, r) = guess_case("main.js", "function boot(root, app) {\n  root.render(app);\n}\n", "root.render", Language::Javascript, 1, 2);
        guess_owner(&mut ctx, "App.js", "import React from 'react';\nexport class App extends React.Component {\n  render() { return null; }\n}\n", "App", "render", Language::Javascript, 2, 3, 4);
        assert_eq!(answer(&ctx, &r), None);
    }

    // Fork name-matcher.ts:25385-25392,25611-25615: Vue component methods are not external guesses.
    #[test]
    fn zit_decline_js_vue_method() {
        let (mut ctx, r) = guess_case("app.js", "function go(form) {\n  form.handleLogin();\n}\n", "form.handleLogin", Language::Javascript, 1, 2);
        ctx.add_file("index.vue", "<template><div/></template>\n<script>\nexport default {\n  methods: {\n    handleLogin() {}\n  }\n}\n</script>\n");
        ctx.add_node(node("index::handleLogin", NodeKind::Method, "handleLogin", "index::handleLogin", "index.vue", Language::Javascript, 5));
        assert_eq!(answer(&ctx, &r), None);
    }

    // Fork name-matcher.ts:25211-25220: an undeclared external type prevents guessing.
    #[test]
    fn zit_decline_js_external_type() {
        let (mut ctx, r) = guess_case("app.js", "function f() {\n  Foo.bar();\n}\n", "Foo.bar", Language::Javascript, 1, 2);
        guess_owner(&mut ctx, "svc.js", "export class Svc {\n  bar() {}\n}\n", "Svc", "bar", Language::Javascript, 1, 2, 3);
        assert_eq!(answer(&ctx, &r), None);
    }

    // Fork name-matcher.ts:25422-25431: a Python standard method name needs owner evidence.
    #[test]
    fn zit_decline_python_setdefault() {
        let (mut ctx, r) = guess_case("app.py", "def f(options, k, v):\n    options.setdefault(k, v)\n", "options.setdefault", Language::Python, 1, 2);
        guess_owner(&mut ctx, "opts.py", "class Registry:\n    def setdefault(self, k, v):\n        pass\n", "Registry", "setdefault", Language::Python, 1, 2, 3);
        assert_eq!(answer(&ctx, &r), None);
    }

    // Fork name-matcher.ts:25403-25407,25454-25486: a Python chain cannot take an unrelated lone method.
    #[test]
    fn zit_decline_python_chain_lone() {
        let (mut ctx, r) = guess_case("app.py", "class App:\n    def run(self):\n        self.a.b.go()\n", "self.a.b.go", Language::Python, 2, 3);
        guess_owner(&mut ctx, "leaf.py", "class Leaf:\n    def go(self):\n        pass\n", "Leaf", "go", Language::Python, 1, 2, 3);
        assert_eq!(answer(&ctx, &r), None);
    }

    // Fork index.ts:1774-1777,3780-3818: built-in Python calls are dropped before guessing.
    #[test]
    fn zit_decline_python_append_dropped() {
        let (mut ctx, r) = guess_case("app.py", "def f(items, x):\n    items.append(x)\n", "items.append", Language::Python, 1, 2);
        guess_owner(&mut ctx, "log.py", "class Ledger:\n    def append(self, x):\n        pass\n", "Ledger", "append", Language::Python, 1, 2, 3);
        assert_eq!(answer(&ctx, &r), None);
    }

    // Fork name-matcher.ts:24834,32270-32275: typed dispatch crosses language and self-target gates.
    #[test]
    fn zit_python_match_receiver_reference_resolves_instance_method() {
        let (mut ctx, r) = fixture("def run():\n    with lock:\n        kit = QueueKit(tmp)\n        kit.send()", "kit.send", Language::Python, 4);
        class(&mut ctx, "QueueKit", Language::Python);
        method(&mut ctx, "QueueKit", "send", Language::Python);
        let got = match_reference(&r, &ctx, &SwiftMemo::default(), &RustMemo::default(), &ExactNameMemo::default(), &GoMemo::default(), &JsImportResolver::new())
            .map(|m| (m.target_node_id, m.resolved_by, m.confidence));
        assert_eq!(got, Some(("QueueKit::send".into(), ResolvedBy::InstanceMethod, 0.9)));
    }
}

// Fork name-matcher.ts:24428-24446: PHP takes `php_receiver`, where a `this->prop.method` call is decided by the
// property's type alone; an untyped property links nothing, though a class `Thing` has the method.
#[test]
fn zut_php_match_receiver_routes_to_php_receiver() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("use.php", "<?php\nclass A {\n    function run() {\n        $this->thing->go();\n        $this->kit->go();\n    }\n    public function __construct(private Kit $kit) {}\n}\n");
    let mut caller = node("caller", NodeKind::Method, "run", "A::run", "use.php", Language::Php, 3);
    caller.end_line = 6;
    ctx.add_node(caller);
    for name in ["Thing", "Kit"] {
        class(&mut ctx, name, Language::Php);
        method(&mut ctx, name, "go", Language::Php);
    }
    let untyped = uref("caller", "this->thing.go", EdgeKind::Calls.into(), "use.php", Language::Php, 4);
    let typed = uref("caller", "this->kit.go", EdgeKind::Calls.into(), "use.php", Language::Php, 5);
    assert_eq!(answer(&ctx, &untyped), None);
    assert_eq!(answer(&ctx, &typed), Some(("Kit::go".into(), ResolvedBy::InstanceMethod, 0.9)));
}

// Fork name-matcher.ts:24374-24409, :25314-25436: C# takes `matchMethodCall`, whose receiver allows dots, so a chained
// `Guard.Against.NullOrWhiteSpace` gets the one method of the name, an extension method: 0.7, instance-method.
#[test]
fn zut_csharp_chained_receiver_takes_the_lone_method_of_the_name() {
    let (mut ctx, r) = fixture("Guard.Against.NullOrWhiteSpace(x);", "Guard.Against.NullOrWhiteSpace", Language::Csharp, 1);
    ctx.add_file("Ext.cs", "static class GuardExt\n{\n    public static string NullOrWhiteSpace(this IGuardClause g, string x) { return x; }\n}\n");
    let mut ext = node("GuardExt::NullOrWhiteSpace", NodeKind::Method, "NullOrWhiteSpace", "GuardExt::NullOrWhiteSpace", "Ext.cs", Language::Csharp, 3);
    ext.end_line = 3;
    ctx.add_node(ext);
    assert_eq!(answer(&ctx, &r), Some(("GuardExt::NullOrWhiteSpace".into(), ResolvedBy::InstanceMethod, 0.7)));
}
