// codechi:test rit
//! A member call guessed by its method's name.

use crate::name_match::ExactNameMemo;
use super::method_name_strategy::method_name_strategy;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::test_support::context_of;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::ResolvedBy;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

fn method(id: &str, qn: &str, file: &str) -> Node {
    let name = qn.rsplit("::").next().unwrap();
    node(id, NodeKind::Method, name, qn, file, Language::Swift, 1)
}

fn guess(
    ctx: &MemoryContext,
    receiver: &str,
    method_name: &str,
    from: &str,
) -> Option<(String, f64)> {
    let r = uref(
        from,
        &format!("{receiver}.{method_name}"),
        EdgeKind::Calls.into(),
        "Sources/U.swift",
        Language::Swift,
        1,
    );
    let m = method_name_strategy(receiver, method_name, &r, ctx, &ExactNameMemo::default(), &JsImportResolver::new())?;
    assert_eq!(
        (m.resolved_by, m.by_name),
        (ResolvedBy::InstanceMethod, true)
    );
    Some((
        ctx.get_node_by_id(&m.target_node_id)?.qualified_name,
        m.confidence,
    ))
}

#[test]
fn zut_the_one_method_of_the_name() {
    let ctx = context_of(vec![method(
        "a",
        "ImageCache::imageCachedType",
        "Sources/C.swift",
    )]);
    assert_eq!(
        guess(&ctx, "anything", "imageCachedType", "c"),
        Some(("ImageCache::imageCachedType".into(), 0.7))
    );
}

#[test]
fn zut_a_std_name_on_a_receiver_that_does_not_name_the_owner_is_no_guess() {
    let ctx = context_of(vec![method("h", "TopKHeap::sorted", "Sources/D.swift")]);
    assert_eq!(guess(&ctx, "arr", "sorted", "c"), None);
    assert_eq!(
        guess(&ctx, "heap", "sorted", "c"),
        Some(("TopKHeap::sorted".into(), 0.7))
    );
    assert_eq!(
        guess(&ctx, "self", "sorted", "c"),
        Some(("TopKHeap::sorted".into(), 0.7))
    );
}

#[test]
fn zut_the_caller_through_another_object_is_no_guess() {
    let ctx = context_of(vec![method("unbind", "W::unbind", "Sources/W.swift")]);
    assert_eq!(guess(&ctx, "wrapped", "unbind", "unbind"), None);
}

#[test]
fn zut_several_are_scored_by_the_receivers_words() {
    let ctx = context_of(vec![
        method("rule", "PermissionRuleEngine::check", "Sources/P.swift"),
        method("job", "JobRunner::check", "Sources/J.swift"),
    ]);
    assert_eq!(
        guess(&ctx, "permissionEngine", "check", "c"),
        Some(("PermissionRuleEngine::check".into(), 0.65))
    );
    assert_eq!(guess(&ctx, "other", "check", "c"), None);
}

fn guess_in(ctx: &MemoryContext, file: &str, language: Language, receiver: &str, name: &str) -> Option<(String, f64)> {
    let r = uref("c", &format!("{receiver}.{name}"), EdgeKind::Calls.into(), file, language, 2);
    let m = method_name_strategy(receiver, name, &r, ctx, &ExactNameMemo::default(), &JsImportResolver::new())?;
    Some((ctx.get_node_by_id(&m.target_node_id)?.qualified_name, m.confidence))
}

fn owned(id: &str, qn: &str, file: &str, language: Language) -> Node {
    let name = qn.rsplit("::").next().unwrap();
    node(id, NodeKind::Method, name, qn, file, language, 1)
}

#[test]
fn zut_a_python_chain_takes_no_lone_guess_but_its_last_link_may_name_the_owner() {
    // name-matcher.ts:25407,25415,25457: one method through a chain goes to the scoring, never the lone guess.
    let mut ctx = MemoryContext::default();
    ctx.add_file("app.py", "self.a.b.go()\n");
    ctx.add_node(owned("leaf", "Leaf::go", "leaf.py", Language::Python));
    assert_eq!(guess_in(&ctx, "app.py", Language::Python, "self.a.b", "go"), None);
    assert_eq!(guess_in(&ctx, "app.py", Language::Python, "b", "go"), Some(("Leaf::go".into(), 0.7)));
    assert_eq!(
        guess_in(&ctx, "app.py", Language::Python, "self.leaf", "go"),
        Some(("Leaf::go".into(), 0.65))
    );
}

#[test]
fn zut_a_python_std_name_needs_a_receiver_naming_its_owner() {
    // name-matcher.ts:25429-25431 with PYTHON_STD_METHODS (:6732-6739).
    let mut ctx = MemoryContext::default();
    ctx.add_file("app.py", "options.setdefault(k, v)\n");
    ctx.add_node(owned("reg", "Registry::setdefault", "opts.py", Language::Python));
    assert_eq!(guess_in(&ctx, "app.py", Language::Python, "options", "setdefault"), None);
    assert_eq!(
        guess_in(&ctx, "app.py", Language::Python, "registry", "setdefault"),
        Some(("Registry::setdefault".into(), 0.7))
    );
}

// Fork name-matcher.ts:7613-7623,25429-25435.
fn untyped_swift(decl: &str, owner: &str, kind: NodeKind, name: &str, call: &str) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file("Decl.swift", decl);
    ctx.add_file("Use.swift", &format!("func run() {{\n{call}\n}}\n"));
    let mut owner_node = node(owner, kind, owner, owner, "Decl.swift", Language::Swift, 1);
    owner_node.end_line = 3;
    ctx.add_node(owner_node);
    ctx.add_node(node("target", NodeKind::Method, name, &format!("{owner}::{name}"), "Decl.swift", Language::Swift, 2));
    ctx
}

fn untyped_guess(ctx: &MemoryContext, file: &str, lang: Language, receiver: &str, name: &str) -> Option<(String, ResolvedBy, bool, f64)> {
    let mut r = uref("caller", &format!("{receiver}.{name}"), EdgeKind::Calls.into(), file, lang, 2);
    // The call starts its line: Swift's keep reads the call site from the ref's column (fork :7619).
    r.column = 0;
    let m = method_name_strategy(receiver, name, &r, ctx, &ExactNameMemo::default(), &JsImportResolver::new())?;
    Some((m.target_node_id, m.resolved_by, m.by_name, m.confidence))
}

#[test]
fn zut_untyped_swift_extended_std_name_with_fitting_labels() {
    let ctx = untyped_swift("extension Substring {\nfunc hasSuffix(_ suffix: String) -> Bool { true }\n}\n", "Substring", NodeKind::Class, "hasSuffix", "prefix.hasSuffix(\" .\")");
    assert_eq!(untyped_guess(&ctx, "Use.swift", Language::Swift, "prefix", "hasSuffix"), Some(("target".into(), ResolvedBy::InstanceMethod, true, 0.7)));
}

#[test]
fn zut_untyped_swift_extended_std_name_with_missing_label_is_dropped() {
    let ctx = untyped_swift("extension Array {\nfunc sorted(limit: Int) -> [Element] { [] }\n}\n", "Array", NodeKind::Class, "sorted", "xs.sorted()");
    assert_eq!(untyped_guess(&ctx, "Use.swift", Language::Swift, "xs", "sorted"), None);
}

#[test]
fn zut_untyped_swift_extended_std_name_with_required_label_is_kept() {
    let ctx = untyped_swift("extension Array {\nfunc sorted(limit: Int) -> [Element] { [] }\n}\n", "Array", NodeKind::Class, "sorted", "xs.sorted(limit: 1)");
    assert_eq!(untyped_guess(&ctx, "Use.swift", Language::Swift, "xs", "sorted"), Some(("target".into(), ResolvedBy::InstanceMethod, true, 0.7)));
}

#[test]
fn zut_untyped_swift_std_name_on_project_type_is_dropped() {
    let ctx = untyped_swift("struct Words {\nfunc hasSuffix(_ s: String) -> Bool { true }\n}\n", "Words", NodeKind::Struct, "hasSuffix", "token.hasSuffix(end)");
    assert_eq!(untyped_guess(&ctx, "Use.swift", Language::Swift, "token", "hasSuffix"), None);
}

fn untyped_objc() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file("Use.m", "@implementation Client\n[widget reload];\n@end\n");
    ctx.add_file("Base.h", "@interface Base\n- (void)reload;\n@end\n");
    ctx.add_node(owned("target", "Base::reload", "Base.h", Language::Objc));
    ctx
}

fn untyped_property(ty: &str) -> MemoryContext {
    let mut ctx = untyped_objc();
    ctx.add_file("Client.h", &format!("@interface Client\n@property (nonatomic, strong) {ty} *thing;\n@end\n"));
    ctx.add_node(node("property", NodeKind::Property, "thing", "Client::thing", "Client.h", Language::Objc, 2));
    ctx.add_file("Derived.h", "@interface Derived : Base\n@end\n");
    ctx.add_node(node("derived", NodeKind::Class, "Derived", "Derived", "Derived.h", Language::Objc, 1));
    ctx
}

#[test]
fn zut_untyped_objc_unrelated_receiver_rejects_lone_guess() {
    let mut ctx = untyped_objc();
    ctx.add_node(owned("engine", "Engine::setX:y:", "Engine.h", Language::Objc));
    assert_eq!(untyped_guess(&ctx, "Use.m", Language::Objc, "widget", "setX:y:"), None);
}

#[test]
fn zut_untyped_objc_receiver_sharing_owner_word_is_kept() {
    let mut ctx = untyped_objc();
    ctx.add_node(owned("engine", "Engine::setX:y:", "Engine.h", Language::Objc));
    assert_eq!(untyped_guess(&ctx, "Use.m", Language::Objc, "engineRef", "setX:y:"), Some(("engine".into(), ResolvedBy::InstanceMethod, true, 0.7)));
}

#[test]
fn zut_untyped_objc_property_type_reaches_owner() {
    let ctx = untyped_property("Derived");
    assert_eq!(untyped_guess(&ctx, "Use.m", Language::Objc, "self.thing", "reload"), Some(("target".into(), ResolvedBy::InstanceMethod, true, 0.7)));
}

#[test]
fn zut_untyped_objc_unrelated_property_type_rejects_guess() {
    let ctx = untyped_property("Other");
    assert_eq!(untyped_guess(&ctx, "Use.m", Language::Objc, "self.thing", "reload"), None);
}

#[test]
fn zut_untyped_objc_capitalized_project_class_reaches_owner() {
    let ctx = untyped_property("Derived");
    assert_eq!(untyped_guess(&ctx, "Use.m", Language::Objc, "Derived", "reload"), Some(("target".into(), ResolvedBy::InstanceMethod, true, 0.7)));
}

#[test]
fn zut_untyped_objc_weak_self_is_kept() {
    let ctx = untyped_objc();
    assert_eq!(untyped_guess(&ctx, "Use.m", Language::Objc, "weakSelf", "reload"), Some(("target".into(), ResolvedBy::InstanceMethod, true, 0.7)));
}

#[test]
fn zut_untyped_swift_non_std_lone_guess_is_unaffected() {
    let ctx = untyped_swift("struct Engine {\nfunc reload() {}\n}\n", "Engine", NodeKind::Struct, "reload", "widget.reload()");
    assert_eq!(untyped_guess(&ctx, "Use.swift", Language::Swift, "widget", "reload"), Some(("target".into(), ResolvedBy::InstanceMethod, true, 0.7)));
}

#[test]
fn zut_a_js_file_assigning_the_member_itself_takes_no_lone_guess_from_elsewhere() {
    // name-matcher.ts:25416: the bundle's own `Sha256.prototype.update` beats the one `update` in another file.
    let mut ctx = MemoryContext::default();
    ctx.add_file("bundle.js", "Sha256.prototype.update = function (d) {};\nbuffer.update(d);\n");
    ctx.add_node(owned("h", "History::update", "history.js", Language::Javascript));
    assert_eq!(guess_in(&ctx, "bundle.js", Language::Javascript, "buffer", "update"), None);
    ctx.add_file("plain.js", "buffer.update(d);\n");
    assert_eq!(
        guess_in(&ctx, "plain.js", Language::Javascript, "buffer", "update"),
        Some(("History::update".into(), 0.7))
    );
}

// Fork name-matcher.ts:25421, :31781-31790: a Lua call through a library table is no lone guess; one through a
// project table is.
#[test]
fn zut_a_lua_library_call_is_no_guess() {
    for (receiver, method_name, qualified, expected) in [
        ("string", "find", "Picker::find", None),
        ("fs", "open", "fs::open", Some(("fs::open".to_string(), 0.7))),
    ] {
        let ctx = context_of(vec![node("m", NodeKind::Method, method_name, qualified, "deps/m.lua", Language::Lua, 1)]);
        let r = uref("c", &format!("{receiver}.{method_name}"), EdgeKind::Calls.into(), "deps/m.lua", Language::Lua, 1);
        let got = method_name_strategy(receiver, method_name, &r, &ctx, &ExactNameMemo::default(), &JsImportResolver::new())
            .and_then(|m| Some((ctx.get_node_by_id(&m.target_node_id)?.qualified_name, m.confidence)));
        assert_eq!(got, expected, "{receiver}.{method_name}");
    }
}

// Fork name-matcher.ts:25429-25431 with GO_STD_METHODS (:7653-7657): a Go standard method name on an untyped receiver
// that does not name the owner is the library type's, so the one project method of the name is no guess; a receiver
// naming the owner, or a name off the list, keeps the lone guess.
#[test]
fn zut_a_go_std_name_on_an_untyped_receiver_is_no_guess() {
    let rows = [
        ("x", "Lock", "mutex::Lock", None),
        ("mutex", "Lock", "mutex::Lock", Some(("mutex::Lock".to_string(), 0.7))),
        ("x", "Walk", "tree::Walk", Some(("tree::Walk".to_string(), 0.7))),
    ];
    let got: Vec<_> = rows
        .iter()
        .map(|&(receiver, method_name, qualified, _)| {
            let ctx = context_of(vec![owned("m", qualified, "lock.go", Language::Go)]);
            (receiver, method_name, guess_in(&ctx, "use.go", Language::Go, receiver, method_name))
        })
        .collect();
    let wanted: Vec<_> = rows.into_iter().map(|(receiver, method_name, _, expected)| (receiver, method_name, expected)).collect();
    assert_eq!(got, wanted);
}

#[test]
fn zut_ruby_untyped_receiver_gate_and_bang_or_predicate_rule() {
    // name-matcher.ts:25432-25435: the one method of a name needs `self` or a receiver sharing a word with its owner;
    // :25429-25431 with RUBY_STD_METHODS (:6840-6853): a core predicate needs the receiver to name the owner;
    // :25455-25456: a `!`/`?` method on a lowercase receiver link takes no receiver-word guess among several, while a
    // constant receiver still does (0.65).
    let mut ctx = MemoryContext::default();
    ctx.add_file("lib/app.rb", "request.raw_body\n");
    for (id, qn, file) in [
        ("raw", "HTTParty::Request::raw_body", "lib/request.rb"),
        ("key", "Config::key?", "lib/config.rb"),
        ("marshal", "MarshalWithFallback::dumped?", "lib/marshal.rb"),
        ("cache", "Cache::dumped?", "lib/cache.rb"),
    ] {
        ctx.add_node(owned(id, qn, file, Language::Ruby));
    }
    for (receiver, name, expected) in [
        ("request", "raw_body", Some(("HTTParty::Request::raw_body", 0.7))),
        ("self", "raw_body", Some(("HTTParty::Request::raw_body", 0.7))),
        ("logger", "raw_body", None),
        ("options", "key?", None),
        ("config", "key?", Some(("Config::key?", 0.7))),
        ("marshal_with_fallback", "dumped?", None),
        ("MarshalWithFallback", "dumped?", Some(("MarshalWithFallback::dumped?", 0.65))),
    ] {
        let expected = expected.map(|(qn, confidence)| (qn.to_string(), confidence));
        assert_eq!(guess_in(&ctx, "lib/app.rb", Language::Ruby, receiver, name), expected, "{receiver}.{name}");
    }
}
