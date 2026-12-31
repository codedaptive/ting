// codechi:test rit
//! `ReferenceResolver::resolve_one` for a Rust `Cls::factory().method()` reference that no ordinary candidate answers.
//! Ordinary import and visible-name answers take precedence; only when neither answers may a validated scoped-chain
//! result answer. The retry runs only the scoped strategy and language gate, not ordinary name strategies.
//! Fork: index.ts:1934-1941 (ordinary target visibility),1958-1967 (defer only without candidates),2349-2357 (scoped-only
//! retry); name-matcher.ts:18589-18604 (matchScopedCallChain).
//!
//! The positive reaches private `Foo::bar` in another file through the validated factory chain. Negative controls
//! reject unvalidated namesakes and non-call references; import and script controls preserve their own routing.
//! The driver's outer Go target-kind, Swift type, generic-parameter and Rust scope gates still apply to the retry's
//! result.

use crate::name_match::ExactNameMemo;
use ::resolve_base::driver::ImportStrategy;
use super::ReferenceResolver;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::context::ResolutionContext;
use crate::name_match::gate_language_match;
use crate::name_match::match_reference;
use crate::rust::RustMemo;
use crate::driver::go::GoMemo;
use crate::swift::type_visibility::SwiftMemo;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::test_support::declared;
use ::resolve_base::test_support::node;
use crate::test_support::rust_project;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::ResolvedBy;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

/// `Foo::new()` returns `Foo`, which has a private `bar` in another file.
const FOO_PRIVATE_BAR: &str = "pub struct Foo;\nimpl Foo {\n    pub fn new() -> Self {\n        Foo\n    }\n    fn bar(&self) {}\n}\n";
/// The call `Foo::new().bar()` on line 3 of b.rs, which names `Foo` from a.rs.
const CHAIN_CALLER: &str = "use crate::a::Foo;\npub fn caller() {\n    Foo::new().bar()\n}\n";
const CHAIN: &str = "Foo::new().bar";

/// The id of the first node with this qualified name.
fn id_of(ctx: &MemoryContext, qualified: &str) -> String {
    let name = qualified.rsplit("::").next().unwrap_or(qualified);
    ctx.get_nodes_by_name(name)
        .into_iter()
        .find(|n| n.qualified_name == qualified)
        .unwrap_or_else(|| panic!("no node {qualified}"))
        .id
}

/// A Rust reference named `name` at `line` of `file`, made by that file's `caller`.
fn call_ref(
    ctx: &MemoryContext,
    name: &str,
    kind: ReferenceKind,
    file: &str,
    line: u32,
) -> UnresolvedRef {
    let from = declared(ctx, file, "caller");
    uref(&from.id, name, kind, file, Language::Rust, line)
}

fn resolve(ctx: &MemoryContext, r: &UnresolvedRef) -> Option<ResolvedRef> {
    ReferenceResolver::new(ctx).resolve_one(r)
}

/// The target and the reference as written, the identity of the edge the driver creates.
fn edge(found: Option<ResolvedRef>) -> Option<(String, String)> {
    found.map(|f| (f.target_node_id, f.original.reference_name))
}

/// An import strategy that answers `target` at 0.5 and admits every reference, as an import binding a name does.
struct Lower {
    target: String,
}

impl ImportStrategy for Lower {
    fn resolve_via_import(
        &self,
        r: &UnresolvedRef,
        _: &dyn ResolutionContext,
    ) -> Option<ResolvedRef> {
        Some(ResolvedRef::new(r, &self.target, 0.5, ResolvedBy::Import))
    }

    fn admits(&self, _: &UnresolvedRef, _: &dyn ResolutionContext) -> bool {
        true
    }
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn u3_a_private_method_reached_through_a_validated_factory_chain_resolves_across_files() {
    // The positive: `Foo::new()` returns `Foo`, which has `bar`; the private `bar` is no ordinary answer visible from
    // b.rs, so the validated chain answers it, and the edge keeps the reference as written.
    let ctx = rust_project(&[("src/a.rs", FOO_PRIVATE_BAR), ("src/b.rs", CHAIN_CALLER)]);
    let r = call_ref(&ctx, CHAIN, EdgeKind::Calls.into(), "src/b.rs", 3);
    assert_eq!(
        edge(resolve(&ctx, &r)),
        Some((id_of(&ctx, "Foo::bar"), CHAIN.to_string()))
    );
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn u3_each_of_two_identical_chain_calls_keeps_its_own_resolved_edge() {
    // Duplicate edges are preserved: each call is its own reference, so the retry answers line 3 and line 4 alike.
    let calls =
        "use crate::a::Foo;\npub fn caller() {\n    Foo::new().bar();\n    Foo::new().bar()\n}\n";
    let ctx = rust_project(&[("src/a.rs", FOO_PRIVATE_BAR), ("src/b.rs", calls)]);
    let bar = id_of(&ctx, "Foo::bar");
    let first = resolve(
        &ctx,
        &call_ref(&ctx, CHAIN, EdgeKind::Calls.into(), "src/b.rs", 3),
    )
    .map(|f| (f.target_node_id, f.original.line));
    let second = resolve(
        &ctx,
        &call_ref(&ctx, CHAIN, EdgeKind::Calls.into(), "src/b.rs", 4),
    )
    .map(|f| (f.target_node_id, f.original.line));
    assert_eq!(first, Some((bar.clone(), 3)));
    assert_eq!(second, Some((bar, 4)));
}

/// `Nope` is declared nowhere, so `Nope::make()` validates no factory; the namesake `Other::bar` is private.
const DECOY: &str = "pub struct Other;\nimpl Other {\n    fn bar(&self) {}\n}\n";
const NO_FACTORY_CALLER: &str = "pub fn caller() {\n    Nope::make().bar()\n}\n";

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn u3_a_synthetic_qualified_name_without_a_factory_gains_no_exemption() {
    // Control: a name that looks like a chain validates nothing, so the private namesake is not reached.
    let ctx = rust_project(&[("src/a.rs", DECOY), ("src/b.rs", NO_FACTORY_CALLER)]);
    let r = call_ref(
        &ctx,
        "Nope::make().bar",
        EdgeKind::Calls.into(),
        "src/b.rs",
        2,
    );
    assert_eq!(edge(resolve(&ctx, &r)), None);
}

/// `Foo::new()` returns a `Foo` with no `bar`; the namesake `Other::bar` is private in another file.
const FACTORY_WITHOUT_MEMBER: &str = "pub struct Foo;\nimpl Foo {\n    pub fn new() -> Self {\n        Foo\n    }\n}\npub struct Other;\nimpl Other {\n    fn bar(&self) {}\n}\n";

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn u3_a_factory_whose_type_lacks_the_member_gains_no_exemption() {
    // Control: the chain validates its factory but not the member, so the namesake of another type is no answer.
    let ctx = rust_project(&[
        ("src/a.rs", FACTORY_WITHOUT_MEMBER),
        ("src/b.rs", CHAIN_CALLER),
    ]);
    let r = call_ref(&ctx, CHAIN, EdgeKind::Calls.into(), "src/b.rs", 3);
    assert_eq!(edge(resolve(&ctx, &r)), None);
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn u3_a_lower_confidence_import_candidate_wins_over_the_scoped_retry() {
    // Fork index.ts:1934-1967: an import answer below 0.9 competes with the visible name answer; only no candidates
    // permits deferral. The imported `helper` (0.5) is the edge; the private `Foo::bar` is not.
    let ctx = rust_project(&[
        ("src/a.rs", FOO_PRIVATE_BAR),
        ("src/b.rs", CHAIN_CALLER),
        ("src/c.rs", "pub fn helper() {}\n"),
    ]);
    let import = Lower {
        target: id_of(&ctx, "helper"),
    };
    let r = call_ref(&ctx, CHAIN, EdgeKind::Calls.into(), "src/b.rs", 3);
    let found = ReferenceResolver::new(&ctx)
        .with_imports(&import)
        .resolve_one(&r);
    assert_eq!(found.map(|f| f.target_node_id), Some(id_of(&ctx, "helper")));
}

const PUB_BAR: &str = "pub struct Foo;\nimpl Foo {\n    pub fn bar(&self) {}\n}\n";
const PATH_CALLER: &str = "use crate::a::Foo;\npub fn caller(foo: &Foo) {\n    Foo::bar(foo)\n}\n";

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn u3_an_ordinary_visible_qualified_call_keeps_its_own_target() {
    // Control: a plain `Foo::bar` path is an ordinary qualified reference, which the retry never answers; the public
    // method is its target.
    let ctx = rust_project(&[("src/a.rs", PUB_BAR), ("src/b.rs", PATH_CALLER)]);
    let r = call_ref(&ctx, "Foo::bar", EdgeKind::Calls.into(), "src/b.rs", 3);
    assert_eq!(
        resolve(&ctx, &r).map(|f| f.target_node_id),
        Some(id_of(&ctx, "Foo::bar"))
    );
}

const PRIVATE_FN: &str = "fn helper() {}\n";
const PATH_TO_PRIVATE: &str = "mod util;\npub fn caller() {\n    util::helper()\n}\n";

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn u3_an_ordinary_private_path_to_another_module_stays_unresolved() {
    // Control: `util::helper` is an ordinary path to a private function; the retry is for chains only.
    let ctx = rust_project(&[("src/util.rs", PRIVATE_FN), ("src/b.rs", PATH_TO_PRIVATE)]);
    let r = call_ref(&ctx, "util::helper", EdgeKind::Calls.into(), "src/b.rs", 3);
    assert_eq!(resolve(&ctx, &r).map(|f| f.target_node_id), None);
}

const DOTTED_CALLER: &str = "pub fn caller() {\n    thing.bar()\n}\n";

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn u3_a_dotted_call_on_an_untyped_receiver_gains_no_exemption() {
    // Control: a dotted receiver is no chain; with no declared type, the private namesake is not reached.
    let ctx = rust_project(&[("src/a.rs", FOO_PRIVATE_BAR), ("src/b.rs", DOTTED_CALLER)]);
    let r = call_ref(&ctx, "thing.bar", EdgeKind::Calls.into(), "src/b.rs", 2);
    assert_eq!(resolve(&ctx, &r).map(|f| f.target_node_id), None);
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn u3_a_chain_that_is_no_call_gains_no_exemption() {
    // Control: a reference that is not a call gets no scoped-chain answer.
    let ctx = rust_project(&[("src/a.rs", FOO_PRIVATE_BAR), ("src/b.rs", CHAIN_CALLER)]);
    let r = call_ref(&ctx, CHAIN, EdgeKind::References.into(), "src/b.rs", 3);
    assert_eq!(resolve(&ctx, &r).map(|f| f.target_node_id), None);
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn u3_a_chain_taken_as_a_function_reference_gains_no_exemption() {
    // Control: a function reference is outside the exemption, whatever its chain shape.
    let ctx = rust_project(&[("src/a.rs", FOO_PRIVATE_BAR), ("src/b.rs", CHAIN_CALLER)]);
    let r = call_ref(&ctx, CHAIN, ReferenceKind::FunctionRef, "src/b.rs", 3);
    assert_eq!(resolve(&ctx, &r).map(|f| f.target_node_id), None);
}

const TS_HELPER: &str = "function make() {}\nclass Foo {\n    bar() {}\n}\n";
const TS_CALLER: &str = "export function caller() {\n    make().bar();\n}\n";

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn u3_a_script_chain_keeps_the_answer_of_its_own_matcher() {
    // Control: a TypeScript `make().bar` is no Rust scoped chain. The driver answers it as the name matcher does,
    // so the same gate applies to both.
    let ctx = rust_project(&[("src/a.ts", TS_HELPER), ("src/b.ts", TS_CALLER)]);
    let r = uref(
        "caller",
        "make().bar",
        EdgeKind::Calls.into(),
        "src/b.ts",
        Language::Typescript,
        2,
    );
    let direct = gate_language_match(
        match_reference(&r, &ctx, &SwiftMemo::default(), &RustMemo::default(), &ExactNameMemo::default(), &GoMemo::default(), &JsImportResolver::new()),
        &r,
        &ctx,
    );
    assert_eq!(
        resolve(&ctx, &r).map(|f| f.target_node_id),
        direct.map(|f| f.target_node_id)
    );
}

/// A Rust factory with no Rust `bar`: the one `bar` is a Kotlin method added to the graph, of another language family.
const FACTORY_ONLY: &str =
    "pub struct Foo;\nimpl Foo {\n    pub fn new() -> Self {\n        Foo\n    }\n}\n";

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn u3_a_retry_into_another_language_family_is_rejected_by_the_language_gate() {
    // Foreign namesakes cannot supply the retry: method lookup filters language families before the language gate.
    let mut ctx = rust_project(&[("src/a.rs", FACTORY_ONLY), ("src/b.rs", CHAIN_CALLER)]);
    ctx.add_node(node(
        "kt-bar",
        NodeKind::Method,
        "bar",
        "Foo::bar",
        "src/Foo.kt",
        Language::Kotlin,
        2,
    ));
    let r = call_ref(&ctx, CHAIN, EdgeKind::Calls.into(), "src/b.rs", 3);
    assert_eq!(resolve(&ctx, &r).map(|f| f.target_node_id), None);
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn u3_a_visible_qualified_chain_answer_wins_without_the_validated_retry() {
    let mut ctx = rust_project(&[("src/a.rs", FOO_PRIVATE_BAR), ("src/b.rs", CHAIN_CALLER)]);
    ctx.add_node(node(
        "visible-qualified",
        NodeKind::Method,
        "bar",
        CHAIN,
        "src/b.rs",
        Language::Rust,
        6,
    ));
    let r = call_ref(&ctx, CHAIN, EdgeKind::Calls.into(), "src/b.rs", 3);
    let found = resolve(&ctx, &r).unwrap();
    assert_eq!(found.target_node_id, "visible-qualified");
    assert_eq!(
        (found.confidence, found.resolved_by),
        (0.95, ResolvedBy::QualifiedName)
    );
    assert_eq!(found.original, r);
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn u3_a_private_synthetic_qualified_chain_answer_cannot_hitchhike_on_the_retry() {
    let mut ctx = rust_project(&[("src/a.rs", FACTORY_ONLY), ("src/b.rs", CHAIN_CALLER)]);
    let mut decoy = node(
        "private-qualified",
        NodeKind::Method,
        "bar",
        CHAIN,
        "src/decoy.rs",
        Language::Rust,
        1,
    );
    decoy.visibility = Some(::shared::Visibility::Private);
    ctx.add_node(decoy);
    let r = call_ref(&ctx, CHAIN, EdgeKind::Calls.into(), "src/b.rs", 3);
    assert_eq!(resolve(&ctx, &r), None);
}
