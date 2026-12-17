//! The framework registry and the driver's contract for framework answers (fork `src/resolution/frameworks/index.ts`
//! and the framework pass of `src/resolution/index.ts`). The driver tests use `Fake` frameworks so each contract is read
//! alone; the default registry contains Express, Svelte, SvelteKit navigation, Vue Router, Astro, Spring, Go, Rust, SwiftUI, UIKit, Vapor, the Swift–Objective-C bridge, CICS and Terraform, in fork order.
//! Svelte's answers are tested by the unit tests in `crates/resolve/src/frameworks/svelte`, the others' in their
//! framework tests. The default registry's order and `register`'s append and replace contracts are unit tests in
//! `crates/resolve/src/frameworks/framework_registry_*_tests.rs`.
//!
//! Package-dependency discovery and post-extraction/cross-file processing are outside these tests. The registry API
//! exercised here is registration, lookup, enumeration and detection, with extraction/resolution on `FrameworkResolver`.
//!
//! The fork's two Markdown import guards are omitted: the pinned fork never produces Markdown-language nodes,
//! so the guards cannot fire and their omission changes no answer. The code-family gate remains active; any future
//! Markdown language support must include its guards.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use ::extract_base::kernel_parse::extract_file;
use ::resolve_context_memory::MemoryContext;
use ::resolve_base_model::context::ResolutionContext;
use ::resolve_base_model::driver::ImportStrategy;
use ::resolve_driver::ReferenceResolver;
use ::resolve_go_memo::GoMemo;
use ::resolve_frameworks::applicable_frameworks;
use ::resolve_frameworks::extract_frameworks;
use ::resolve_frameworks::resolving_frameworks;
use ::resolve_frameworks::FrameworkRegistry;
use ::resolve_framework_api::FrameworkResolver;
use ::resolve_qualified::match_by_qualified_name;
use ::resolve_driver::match_reference;
use ::resolve_name_memo::ExactNameMemo;
use ::resolve_scope_data::RustMemo;
use ::resolve_type_memo::SwiftMemo;
use ::resolve_base_resolver::JsImportResolver;
use ::resolve_base_model::types::ResolvedBy;
use ::resolve_base_model::types::ResolvedRef;
use ::resolve_base_model::types::UnresolvedRef;
use ::shared_model::Edge;
use ::shared_model::EdgeKind;
use ::shared_model::Language;
use ::shared_model::Node;
use ::shared_model::NodeKind;
use ::shared_model::ReferenceKind;
use ::shared_model::UnresolvedReference;

use crate::frameworks_support::{hand_node, persist, reference, Fake, Log, Project};

fn names_of(list: &[Arc<dyn FrameworkResolver>]) -> Vec<String> {
    list.iter().map(|f| f.name().to_string()).collect()
}

fn list(items: Vec<Fake>) -> Vec<Arc<dyn FrameworkResolver>> {
    items
        .into_iter()
        .map(|f| Arc::new(f) as Arc<dyn FrameworkResolver>)
        .collect()
}

fn swift_call(name: &str) -> ::resolve_base_model::types::UnresolvedRef {
    reference(
        "fn:App/Caller.swift:caller:1",
        name,
        ReferenceKind::Edge(EdgeKind::Calls),
        Language::Swift,
        "App/Caller.swift",
        2,
    )
}

/// A Swift function `zz_target` in `App/Target.swift`, and the context holding it.
fn target_ctx() -> (MemoryContext, Node) {
    let target = hand_node(
        NodeKind::Function,
        "zz_target",
        "zz_target",
        "App/Target.swift",
        Language::Swift,
        1,
    );
    let mut ctx = MemoryContext::default();
    ctx.add_file("App/Target.swift", "func zz_target() {}\n");
    ctx.add_node(target.clone());
    (ctx, target)
}

#[test]
fn rit_a_detect_error_leaves_only_that_framework_out() {
    let mut registry = FrameworkRegistry::default();
    registry.register(Arc::new(Fake::new("broken").detects(Err("no manifest".into()))));
    registry.register(Arc::new(Fake::new("fine")));
    let found = registry.detect(&MemoryContext::default());
    assert_eq!(names_of(&found), ["fine"]);
}

/// A test-local import strategy: every reference resolves through the import to `target` at `confidence`.
struct FixedImport {
    target: String,
    confidence: f64,
}

impl ImportStrategy for FixedImport {
    fn resolve_via_import(&self, r: &UnresolvedRef, _ctx: &dyn ResolutionContext) -> Option<ResolvedRef> {
        Some(ResolvedRef::new(r, &self.target, self.confidence, ResolvedBy::Import))
    }

    fn admits(&self, _r: &UnresolvedRef, _ctx: &dyn ResolutionContext) -> bool {
        true
    }
}

/// The two targets `zz_pair` may resolve to: the framework's and the import's.
fn pair_targets() -> (Node, Node) {
    (
        hand_node(NodeKind::Function, "zz_pair_fw", "zz_pair_fw", "App/Frame.swift", Language::Swift, 1),
        hand_node(NodeKind::Function, "zz_pair_imp", "zz_pair_imp", "App/Imported.swift", Language::Swift, 1),
    )
}

/// The target a Swift call to `zz_pair` resolves to, when the framework answers at `fw` and the import at `imp`. No
/// ordinary node carries the name `zz_pair`, so only the two candidates can answer.
fn pair_answer(fw: f64, imp: f64) -> Option<String> {
    let (frame, imported) = pair_targets();
    let mut ctx = MemoryContext::default();
    ctx.add_file("App/Caller.swift", "func caller() { zz_pair() }\n");
    ctx.add_file("App/Frame.swift", "func zz_pair_fw() {}\n");
    ctx.add_file("App/Imported.swift", "func zz_pair_imp() {}\n");
    ctx.add_node(frame.clone());
    ctx.add_node(imported.clone());
    let mut registry = FrameworkRegistry::default();
    registry.register(Arc::new(
        Fake::new("frame")
            .languages(&[Language::Swift])
            .claims("zz_pair")
            .answers("zz_pair", &frame.id, fw),
    ));
    let strategy = FixedImport {
        target: imported.id.clone(),
        confidence: imp,
    };
    let resolver = ReferenceResolver::new(&ctx).with_imports(&strategy).with_frameworks(registry);
    let call = reference("fn:App/Caller.swift:caller:1", "zz_pair", ReferenceKind::Edge(EdgeKind::Calls), Language::Swift, "App/Caller.swift", 1);
    resolver.resolve_one(&call).map(|a| a.target_node_id)
}

/// The default registry plus one fake that claims `claim` in `language`, answers it with `target` at `confidence`,
/// and logs its detection, cache-clear and resolution calls.
fn claimer(language: Language, claim: &str, target: &str, confidence: f64, log: Log) -> FrameworkRegistry {
    let mut registry = FrameworkRegistry::default();
    registry.register(Arc::new(
        Fake::new("claimer")
            .languages(&[language])
            .claims(claim)
            .answers(claim, target, confidence)
            .logged(log),
    ));
    registry
}

/// The Swift file that declares the nested protocol `Kit.Runner`.
const KIT: &str = "enum Kit {\n    protocol Runner {}\n}\n";

/// Reads `content` with the kernel, as an indexed file of `language`: its text and nodes go into `ctx`, and the
/// unresolved references the kernel gave it are returned.
fn read_file(ctx: &mut MemoryContext, path: &str, content: &str, language: Language) -> Vec<UnresolvedReference> {
    let found = extract_file(path, content, language).unwrap_or_else(|e| panic!("extracting {path}: {e:?}"));
    ctx.add_file(path, content);
    for n in found.nodes {
        ctx.add_node(n);
    }
    found.unresolved_references
}

/// The kernel's inheritance reference spelled `written`, as resolver input. The kernel gives a qualified Swift
/// inheritance entry as one dotted reference (`class QC: Kit.Runner` extends `Kit.Runner`, at the user type; kernel
/// swift.rs `extract_inheritance`, fork e338c283 `__tests__/swift-qualified-inheritance.test.ts` header), so the test
/// takes it as extracted.
fn dotted_supertype(refs: &[UnresolvedReference], written: &str, ctx: &MemoryContext) -> UnresolvedRef {
    let kernel = refs
        .iter()
        .find(|r| r.reference_name == written)
        .expect("the kernel's inheritance reference");
    UnresolvedRef::from_reference(kernel, ctx)
}

/// A Swift type `Outer` with a nested `Inner`, and a call to `Inner` inside `Outer`'s own method `f`.
const OUTER: &str = "struct Outer {\n    struct Inner {}\n    func f() { Inner() }\n}\n";

/// Rust for the Answer(None) case: `shared` is typed `Rc<Widget>`, so `clone` is the wrapper's own std method (line 4).
const RC_CLONE: &str = "struct Widget {}\nfn caller() {\n    let shared: Rc<Widget> = make_shared();\n    shared.clone();\n}\n";

/// Rust for the shared-fallback cases: `Widget::tally` is the one project method `tally` (line 3), and `shared` is bound by
/// `let` to a call no file declares (`TALLY_UNREAD`, the call on line 7) or not bound at all (`TALLY_UNBOUND`, line 6).
const TALLY_UNREAD: &str = "struct Widget {}\nimpl Widget {\n    fn tally(&self) {}\n}\nfn caller() {\n    let shared = make_shared();\n    shared.tally();\n}\n";
const TALLY_UNBOUND: &str = "struct Widget {}\nimpl Widget {\n    fn tally(&self) {}\n}\nfn caller() {\n    shared.tally();\n}\n";

/// The id of the first indexed node named `name` in `ctx`; panics when there is none.
fn id_named(ctx: &MemoryContext, name: &str) -> String {
    ctx.get_nodes_by_name(name).first().unwrap_or_else(|| panic!("the {name} node")).id.clone()
}

pub(crate) mod detection;
pub(crate) mod caches;
pub(crate) mod ranking;
pub(crate) mod claims;
pub(crate) mod families;
pub(crate) mod languages;
pub(crate) mod imports;
pub(crate) mod scope;
pub(crate) mod visibility;
pub(crate) mod receivers;
