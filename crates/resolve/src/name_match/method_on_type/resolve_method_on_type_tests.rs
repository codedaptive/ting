// codechi:test rit
//! A method looked up on a type, then on what the type conforms to.

use super::resolve_method_on_type::resolve_method_on_type;
use ::resolve_base::context::MemoryContext;
use crate::swift::type_visibility::SwiftMemo;
use ::resolve_base::test_support::node;
use crate::test_support::rust_project;
use crate::test_support::swift_project;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::ResolvedBy;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

fn call(file: &str, kind: ReferenceKind) -> UnresolvedRef {
    uref("caller", "x.parse", kind, file, Language::Swift, 3)
}

fn target(ctx: &MemoryContext, type_name: &str, method: &str, r: &UnresolvedRef) -> Option<String> {
    let memo = SwiftMemo::default();
    resolve_method_on_type(
        type_name,
        method,
        r,
        ctx,
        &memo,
        0.9,
        ResolvedBy::InstanceMethod,
    )
    .map(|m| ctx_qn(ctx, &m.target_node_id))
}

fn ctx_qn(ctx: &MemoryContext, id: &str) -> String {
    use ::resolve_base::context::ResolutionContext;
    let n = ctx.get_node_by_id(id).expect("target node");
    format!("{}@{}", n.qualified_name, n.file_path)
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn the_types_own_method_not_a_namesakes() {
    let ctx = swift_project(&[(
        "Sources/A/P.swift",
        "final class Parser {\n    func parse() -> Int { 0 }\n}\nfinal class Lexer {\n    func parse() -> Int { 1 }\n}\n",
    )]);
    let r = call("Sources/A/Use.swift", EdgeKind::Calls.into());
    assert_eq!(
        target(&ctx, "Parser", "parse", &r).as_deref(),
        Some("Parser::parse@Sources/A/P.swift")
    );
    assert_eq!(target(&ctx, "Tape", "parse", &r), None);
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn the_answer_carries_the_confidence_and_strategy_asked_for() {
    let ctx = swift_project(&[(
        "Sources/A/P.swift",
        "struct Parser {\n    func parse() {}\n}\n",
    )]);
    let r = call("Sources/A/Use.swift", EdgeKind::Calls.into());
    let memo = SwiftMemo::default();
    let found = resolve_method_on_type(
        "Parser",
        "parse",
        &r,
        &ctx,
        &memo,
        0.85,
        ResolvedBy::InstanceMethod,
    )
    .expect("resolved");
    assert_eq!(found.confidence, 0.85);
    assert_eq!(found.resolved_by, ResolvedBy::InstanceMethod);
}

#[test]
fn of_two_same_named_owners_the_call_sites_file_first() {
    let mut a = node(
        "a",
        NodeKind::Method,
        "log",
        "Logger::log",
        "a/L.swift",
        Language::Swift,
        2,
    );
    a.end_line = 2;
    let mut b = node(
        "b",
        NodeKind::Method,
        "log",
        "Logger::log",
        "b/L.swift",
        Language::Swift,
        2,
    );
    b.end_line = 2;
    let mut ctx = MemoryContext::default();
    ctx.add_node(a);
    ctx.add_node(b);
    let r = call("b/L.swift", EdgeKind::Calls.into());
    assert_eq!(
        target(&ctx, "Logger", "log", &r).as_deref(),
        Some("Logger::log@b/L.swift")
    );
    let r = call("c/Use.swift", EdgeKind::Calls.into());
    assert_eq!(
        target(&ctx, "Logger", "log", &r).as_deref(),
        Some("Logger::log@a/L.swift")
    );
}

#[test]
fn a_function_value_takes_only_a_single_match() {
    let a = node(
        "a",
        NodeKind::Method,
        "log",
        "Logger::log",
        "a/L.swift",
        Language::Swift,
        2,
    );
    let b = node(
        "b",
        NodeKind::Method,
        "log",
        "Logger::log",
        "b/L.swift",
        Language::Swift,
        2,
    );
    let mut ctx = MemoryContext::default();
    ctx.add_node(a);
    ctx.add_node(b);
    let r = call("b/L.swift", ReferenceKind::FunctionRef);
    assert_eq!(target(&ctx, "Logger", "log", &r), None);
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_method_an_extended_only_supertype_supplies() {
    let ctx = swift_project(&[
        (
            "App/Card.swift",
            "import SwiftUI\nextension View {\n    func cardStyle() -> some View { padding() }\n}\n",
        ),
        (
            "App/Home.swift",
            "import SwiftUI\nstruct HomeView: View {\n    var body: some View { Text(\"a\") }\n}\n",
        ),
    ]);
    let r = call("App/Use.swift", EdgeKind::Calls.into());
    assert_eq!(
        target(&ctx, "HomeView", "cardStyle", &r).as_deref(),
        Some("View::cardStyle@App/Card.swift")
    );
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_method_a_declared_supertype_supplies_and_a_cycle_ends() {
    let ctx = swift_project(&[(
        "Sources/A/T.swift",
        "class Base {\n    func run() {}\n}\nclass Mid: Base {}\nclass Leaf: Mid {}\nprotocol P: Q {}\nprotocol Q: P {}\n",
    )]);
    let r = call("Sources/A/Use.swift", EdgeKind::Calls.into());
    assert_eq!(
        target(&ctx, "Leaf", "run", &r).as_deref(),
        Some("Base::run@Sources/A/T.swift")
    );
    assert_eq!(target(&ctx, "P", "run", &r), None);
}

#[test]
fn a_method_of_another_language_family_is_not_the_types() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node(
        "k",
        NodeKind::Method,
        "parse",
        "Parser::parse",
        "a/P.kt",
        Language::Kotlin,
        2,
    ));
    let r = call("Sources/A/Use.swift", EdgeKind::Calls.into());
    assert_eq!(target(&ctx, "Parser", "parse", &r), None);
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn u3_rust_the_inherent_method_answers_a_function_reference_beside_a_trait_method() {
    use ::resolve_base::context::ResolutionContext;
    // fork name-matcher.ts:14221-14228: where one Rust type has the name, its inherent method is picked before a
    // trait's of that name, which makes the one match a function reference needs (line 7 is the inherent `bar`).
    let src = "pub struct Foo;\npub trait Tick { fn bar(&self); }\nimpl Tick for Foo {\n    fn bar(&self) {}\n}\nimpl Foo {\n    pub fn bar(&self) {}\n}\n";
    let ctx = rust_project(&[("src/lib.rs", src)]);
    let r = uref(
        "caller",
        "Foo::bar",
        ReferenceKind::FunctionRef,
        "src/lib.rs",
        Language::Rust,
        1,
    );
    let answer = resolve_method_on_type(
        "Foo",
        "bar",
        &r,
        &ctx,
        &SwiftMemo::default(),
        0.9,
        ResolvedBy::InstanceMethod,
    );
    let line = answer
        .and_then(|m| ctx.get_node_by_id(&m.target_node_id))
        .map(|n| n.start_line);
    assert_eq!(line, Some(7));
}

/// The file and start line of the method `resolve_method_on_type` answers for `type_name::method` in a Rust fixture.
fn rust_target(
    ctx: &MemoryContext,
    type_name: &str,
    method: &str,
    r: &UnresolvedRef,
    by: ResolvedBy,
) -> Option<(String, u32)> {
    use ::resolve_base::context::ResolutionContext;
    resolve_method_on_type(type_name, method, r, ctx, &SwiftMemo::default(), 0.9, by)
        .and_then(|m| ctx.get_node_by_id(&m.target_node_id))
        .map(|n| (n.file_path, n.start_line))
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn u3_rust_inherent_wins_a_same_file_mixed_pool_over_the_trait_method_written_first() {
    // fork name-matcher.ts:14221-14228: the inherent `bar` (line 7) is picked before the trait impl written first (line 4).
    let src = "pub struct Foo;\npub trait Tick { fn bar(&self); }\nimpl Tick for Foo {\n    fn bar(&self) {}\n}\nimpl Foo {\n    pub fn bar(&self) {}\n}\n";
    let ctx = rust_project(&[("src/lib.rs", src)]);
    let r = uref(
        "caller",
        "Foo::bar",
        EdgeKind::Calls.into(),
        "src/lib.rs",
        Language::Rust,
        1,
    );
    assert_eq!(
        rust_target(&ctx, "Foo", "bar", &r, ResolvedBy::InstanceMethod),
        Some(("src/lib.rs".to_string(), 7))
    );
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn u3_rust_inherent_wins_over_a_trait_method_in_the_callers_own_file() {
    // fork name-matcher.ts:14221-14228 runs before the same-file preference: the caller's file holds the trait impl,
    // another file the inherent method, and the inherent one answers.
    let ctx = rust_project(&[
        (
            "src/a.rs",
            "pub struct Foo;\npub trait Tick { fn bar(&self); }\nimpl Tick for Foo {\n    fn bar(&self) {}\n}\n",
        ),
        ("src/b.rs", "use crate::a::Foo;\nimpl Foo {\n    pub fn bar(&self) {}\n}\n"),
    ]);
    let r = uref(
        "caller",
        "Foo::bar",
        EdgeKind::Calls.into(),
        "src/a.rs",
        Language::Rust,
        1,
    );
    assert_eq!(
        rust_target(&ctx, "Foo", "bar", &r, ResolvedBy::InstanceMethod),
        Some(("src/b.rs".to_string(), 3))
    );
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn u3_rust_a_duplicate_declared_type_keeps_its_mixed_pool_open_for_a_function_reference() {
    // fork name-matcher.ts:14225-14227: two declared types named `Foo` switch inherent-first off, so the three `bar`s stay
    // a pool that a function reference cannot pick one of.
    let ctx = rust_project(&[
        (
            "src/a.rs",
            "pub struct Foo;\npub trait Tick { fn bar(&self); }\nimpl Tick for Foo {\n    fn bar(&self) {}\n}\nimpl Foo {\n    pub fn bar(&self) {}\n}\n",
        ),
        ("src/b.rs", "pub struct Foo;\nimpl Foo {\n    pub fn bar(&self) {}\n}\n"),
    ]);
    let r = uref(
        "caller",
        "Foo::bar",
        ReferenceKind::FunctionRef,
        "src/a.rs",
        Language::Rust,
        1,
    );
    assert_eq!(
        rust_target(&ctx, "Foo", "bar", &r, ResolvedBy::InstanceMethod),
        None
    );
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn u3_rust_inherent_ignores_a_namesake_of_another_language_family() {
    // The method's family is the reference's: a Kotlin `Foo::bar` is no candidate for a Rust reference.
    let mut ctx = rust_project(&[(
        "src/lib.rs",
        "pub struct Foo;\nimpl Foo {\n    pub fn bar(&self) {}\n}\n",
    )]);
    ctx.add_node(node(
        "kt",
        NodeKind::Method,
        "bar",
        "Foo::bar",
        "src/Foo.kt",
        Language::Kotlin,
        2,
    ));
    let r = uref(
        "caller",
        "Foo::bar",
        ReferenceKind::FunctionRef,
        "src/lib.rs",
        Language::Rust,
        1,
    );
    assert_eq!(
        rust_target(&ctx, "Foo", "bar", &r, ResolvedBy::InstanceMethod),
        Some(("src/lib.rs".to_string(), 3))
    );
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn u3_rust_a_type_without_the_method_takes_the_trait_default_it_conforms_to() {
    // fork: the type's own methods first, then its supertypes; `impl Tick for Foo` brings the default `bar`.
    let ctx = rust_project(&[(
        "src/lib.rs",
        "pub struct Foo;\npub trait Tick {\n    fn bar(&self) {}\n}\nimpl Tick for Foo {}\n",
    )]);
    let r = uref(
        "caller",
        "Foo::bar",
        EdgeKind::Calls.into(),
        "src/lib.rs",
        Language::Rust,
        1,
    );
    assert_eq!(
        rust_target(&ctx, "Foo", "bar", &r, ResolvedBy::InstanceMethod),
        Some(("src/lib.rs".to_string(), 3))
    );
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn u3_rust_the_types_own_method_answers_before_a_conformed_trait_default() {
    // fork: own methods are searched before supertypes, so the inherent `bar` (line 7) beats the default (line 3).
    let src = "pub struct Foo;\npub trait Tick {\n    fn bar(&self) {}\n}\nimpl Tick for Foo {}\nimpl Foo {\n    pub fn bar(&self) {}\n}\n";
    let ctx = rust_project(&[("src/lib.rs", src)]);
    let r = uref(
        "caller",
        "Foo::bar",
        ReferenceKind::FunctionRef,
        "src/lib.rs",
        Language::Rust,
        1,
    );
    assert_eq!(
        rust_target(&ctx, "Foo", "bar", &r, ResolvedBy::InstanceMethod),
        Some(("src/lib.rs".to_string(), 7))
    );
}

#[test]
fn zut_a_ruby_type_takes_nothing_its_ancestry_answers() {
    // fork name-matcher.ts:16366-16371: a Ruby value's ancestry is `resolve_method_on_ruby_type`'s step, so here
    // `Widget`, whose `helper` comes only from `include Helpers` on its base, gives none.
    use crate::name_match::ruby_scope::ruby_fixture::ruby_project;
    let ctx = ruby_project();
    let r = uref("widget-run", "x.y", EdgeKind::Calls.into(), "lib/base.rb", Language::Ruby, 21);
    let memo = SwiftMemo::default();
    let found = resolve_method_on_type("Widget", "helper", &r, &ctx, &memo, 0.9, ResolvedBy::InstanceMethod);
    assert_eq!(found.map(|m| m.target_node_id), None);
}
