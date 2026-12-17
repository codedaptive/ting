// codechi:test rit
//! `visible_name_match`, driven through `resolve_one`: it drops a name match whose target the reference's file
//! cannot name (fork index.ts:1940, `isVisibleAcrossFiles` on the name-matching pipeline's answer), including a Go
//! name written through a package that does not hold the target (fork name-matcher.ts:4194-4200); the import strategy's answer is not checked.

use ::resolve_base::driver::ImportStrategy;
use super::ReferenceResolver;
use ::resolve_base::context::{MemoryContext, ResolutionContext};
use ::resolve_base::test_support::context_of;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::ResolvedBy;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::shared::Visibility;

/// An import strategy that answers `target` at 0.5 and admits every reference.
struct Weak {
    target: &'static str,
}

impl ImportStrategy for Weak {
    fn resolve_via_import(
        &self,
        r: &UnresolvedRef,
        _: &dyn ResolutionContext,
    ) -> Option<ResolvedRef> {
        Some(ResolvedRef::new(r, self.target, 0.5, ResolvedBy::Import))
    }

    fn admits(&self, _: &UnresolvedRef, _: &dyn ResolutionContext) -> bool {
        true
    }
}

fn func(id: &str, name: &str, file: &str, language: Language) -> Node {
    node(id, NodeKind::Function, name, name, file, language, 1)
}

fn call(name: &str, file: &str, language: Language) -> UnresolvedRef {
    uref("caller", name, EdgeKind::Calls.into(), file, language, 20)
}

fn pick(r: &UnresolvedRef, nodes: Vec<Node>, imports: Option<&Weak>) -> Option<String> {
    let ctx = context_of(nodes);
    let resolver = ReferenceResolver::new(&ctx);
    let resolver = match imports {
        Some(i) => resolver.with_imports(i),
        None => resolver,
    };
    resolver.resolve_one(r).map(|m| m.target_node_id)
}

/// Fork 4fdda779, src/resolution/name-matcher.ts:3224-3228,3235-3237,4194-4200.
#[test]
fn resolve_one_visibility_go_external_handler_alias_is_not_a_target() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("go.mod", "module github.com/go-chi/chi/v5\n");
    ctx.add_file("mux.go", "package chi\nimport \"net/http\"\ntype Mux struct { handler http.Handler }\n");
    ctx.add_file("example/main.go", "package main\ntype Handler func() error\n");
    ctx.add_node(node("mux", NodeKind::Struct, "Mux", "Mux", "mux.go", Language::Go, 3));
    ctx.add_node(node("alias", NodeKind::TypeAlias, "Handler", "Handler", "example/main.go", Language::Go, 2));
    let mut r = uref("mux", "Handler", EdgeKind::References.into(), "mux.go", Language::Go, 3);
    r.column = 31;
    assert_eq!(ReferenceResolver::new(&ctx).resolve_one(&r).map(|m| m.target_node_id), None);
}

/// Fork 4fdda779, src/resolution/name-matcher.ts:3288-3296,4199-4202.
#[test]
fn resolve_one_visibility_go_bare_handler_alias_in_same_package_resolves() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("mux.go", "package chi\ntype Mux struct { handler Handler }\n");
    ctx.add_file("handler.go", "package chi\ntype Handler func() error\n");
    ctx.add_node(node("mux", NodeKind::Struct, "Mux", "Mux", "mux.go", Language::Go, 2));
    ctx.add_node(node("alias", NodeKind::TypeAlias, "Handler", "Handler", "handler.go", Language::Go, 2));
    let mut r = uref("mux", "Handler", EdgeKind::References.into(), "mux.go", Language::Go, 2);
    r.column = 26;
    assert_eq!(ReferenceResolver::new(&ctx).resolve_one(&r).map(|m| m.target_node_id).as_deref(), Some("alias"));
}

#[test]
fn another_files_private_swift_function_is_no_target() {
    let mut reset = func("reset", "reset", "App/Store.swift", Language::Swift);
    reset.visibility = Some(Visibility::Private);
    let from_view = call("reset", "App/View.swift", Language::Swift);
    assert_eq!(pick(&from_view, vec![reset.clone()], None), None);
    let from_store = call("reset", "App/Store.swift", Language::Swift);
    assert_eq!(pick(&from_store, vec![reset], None), Some("reset".into()));
}

#[test]
fn production_code_never_names_a_test_suites_function_but_a_test_does() {
    let fixture = func(
        "fx",
        "makeFixture",
        "test/functional/helpers.ts",
        Language::Typescript,
    );
    let from_src = call("makeFixture", "src/columns.ts", Language::Typescript);
    assert_eq!(pick(&from_src, vec![fixture.clone()], None), None);
    let from_test = call(
        "makeFixture",
        "test/functional/record.test.ts",
        Language::Typescript,
    );
    assert_eq!(pick(&from_test, vec![fixture], None), Some("fx".into()));
}

#[test]
fn a_dropped_name_match_leaves_the_import_answer_which_is_not_checked() {
    let suite = func(
        "suite",
        "makeFixture",
        "test/functional/helpers.ts",
        Language::Typescript,
    );
    let imported = func(
        "imp",
        "other",
        "test/functional/other.ts",
        Language::Typescript,
    );
    let from_src = call("makeFixture", "src/columns.ts", Language::Typescript);
    let imports = Weak { target: "imp" };
    assert_eq!(
        pick(&from_src, vec![suite, imported], Some(&imports)),
        Some("imp".into())
    );
}
