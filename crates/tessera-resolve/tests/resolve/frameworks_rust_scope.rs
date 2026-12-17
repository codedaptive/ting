//! Rust framework answers and the Rust gates through the driver: a project with a root `Cargo.toml`, so
//! `ReferenceResolver::new` detects the Rust framework, the kernel's own references, and `resolve_one`, the fork's
//! `resolveOneIn` (index.ts 1458–1538).
//!
//! (a) Each rejection beside its permitted counterpart, the same shape in scope:
//! - std supertype: an `implements` whose name a `use` takes from std never names a project namesake (index.ts 4133,
//!   `isBoundToOutOfRepoImport` → `isRustNameFromStd`); through `use crate::…` the framework's `Service` branch
//!   (rust.ts 57–68) links the project trait.
//! - outside type path: `J::from` through `use serde_json::Value as J` never reaches a project impl for another type
//!   (index.ts 4188, `isRustPathCallReachable`); `Thing::from` reaches its own.
//! - foreign impl: `String::from("dx")` never reaches the project's `impl From<Idi> for String`; `String::from(Idi::…)`
//!   does (index.ts 4189, `isRustForeignImplCallable`).
//!
//! The fork's Rust framework looks a name up whole (`pickByNameAndKind`, `getNodesByName(ref.referenceName)`, of the
//! function, struct and trait kinds, never a method) or matches it to `^[a-z_]+$` (`resolveModule`). So the kernel's
//! own path calls (`J::from`, `String::from`) have no framework candidate: those pairs assert that the framework
//! answers nothing while the gates still hold with it detected.
//!
//! Framework answers through the call gates (`gate_rust_scope` 43–48) use fork-shaped resolver input: a function node
//! carrying a path call's whole spelling (`J::make_handler`), which is what the fork's `_handler` branch
//! (rust.ts 44–55) would be handed by `getNodesByName`, at the line of the real `fn make_handler` the fixture indexes.
//! - outside type path: the framework's `J::make_handler` candidate is rejected (`is_rust_path_call_reachable` 28–29:
//!   a target with no trait-impl header); `Thing::make_handler` through `use crate::Thing` passes (25–26).
//! - foreign impl, permitted side only: the Rust framework's `String::make_handler` answer is a function, which
//!   `is_rust_foreign_impl_callable` passes at once (13–14). For normally indexed source, its rejection of a Rust
//!   framework answer is unreachable because the name branches and module fallback cannot answer with a method; the
//!   ordering argument and the limits of this claim are beside the test below.
//!
//! (b) A retained framework candidate (below 0.9) against the shared Rust routing's late retry
//! (`match_rust_scoped_fallback`, the driver's `resolve_framework_or_ordinary` 35–39; index.ts 1958–1967 defers only
//! without candidates): with the framework's `_handler` candidate present the retry does not answer; with it absent
//! the retry does.

use std::sync::Arc;

use ::source_model::detect_language;
use ::extract_base::kernel_parse::extract_file;
use ::resolve_context_memory::MemoryContext;
use ::resolve_base_model::context::ResolutionContext;
use ::resolve_driver::ReferenceResolver;
use ::resolve_frameworks::FrameworkRegistry;
use ::resolve_framework_api::FrameworkResolver;
use ::resolve_scope_data::RustMemo;
use ::resolve_base_model::types::UnresolvedRef;
use ::shared_model::EdgeKind;
use ::shared_model::Language;
use ::shared_model::NodeKind;
use ::shared_model::ReferenceKind;

use crate::frameworks_support::hand_node;

fn rust() -> Arc<dyn FrameworkResolver> {
    FrameworkRegistry::default().get("rust").expect("the rust resolver")
}

/// Files run through the kernel into a `MemoryContext` (a `.toml` is on disk only), with the references it made.
struct Indexed {
    ctx: MemoryContext,
    refs: Vec<UnresolvedRef>,
}

fn index(files: &[(&str, &str)]) -> Indexed {
    let mut ctx = MemoryContext::default();
    let mut raw = Vec::new();
    for (path, content) in files {
        if path.ends_with(".toml") {
            ctx.add_disk_file(path, content);
            continue;
        }
        let language = detect_language(path, Some(content), None);
        let found = extract_file(path, content, language).unwrap_or_else(|e| panic!("extracting {path}: {e:?}"));
        ctx.add_file(path, content);
        for n in found.nodes {
            ctx.add_node(n);
        }
        raw.extend(found.unresolved_references);
    }
    let refs = raw.iter().map(|r| UnresolvedRef::from_reference(r, &ctx)).collect();
    Indexed { ctx, refs }
}

impl Indexed {
    /// The kernel's reference named `name` of `kind` in `file`.
    fn reference(&self, file: &str, name: &str, kind: EdgeKind) -> UnresolvedRef {
        self.refs
            .iter()
            .find(|r| r.file_path == file && r.reference_name == name && r.reference_kind == ReferenceKind::Edge(kind))
            .unwrap_or_else(|| panic!("no {kind:?} reference {name} in {file}"))
            .clone()
    }

    /// The driver's answer, as `file:qualified name` of the target.
    fn driver(&self, r: &UnresolvedRef) -> Option<String> {
        let found = ReferenceResolver::new(&self.ctx).resolve_one(r)?;
        let t = self.ctx.get_node_by_id(&found.target_node_id)?;
        Some(format!("{}:{}", t.file_path, t.qualified_name))
    }

    /// The Rust framework's own answer, as `file:qualified name` of the target and the confidence.
    fn framework(&self, r: &UnresolvedRef) -> Option<(String, f64)> {
        let found = rust().resolve(r, &self.ctx, &RustMemo::default())?;
        let t = self.ctx.get_node_by_id(&found.target_node_id)?;
        Some((format!("{}:{}", t.file_path, t.qualified_name), found.confidence))
    }

    /// The driver's answer as the target's id, where a hand node and a kernel node share `file:qualified name`.
    fn driver_id(&self, r: &UnresolvedRef) -> Option<String> {
        ReferenceResolver::new(&self.ctx).resolve_one(r).map(|found| found.target_node_id)
    }

    /// The Rust framework's own answer as the target's id and the confidence.
    fn framework_id(&self, r: &UnresolvedRef) -> Option<(String, f64)> {
        rust().resolve(r, &self.ctx, &RustMemo::default()).map(|found| (found.target_node_id, found.confidence))
    }

    fn rust_is_detected(&self) -> bool {
        rust().detect(&self.ctx) == Ok(true)
    }
}

const MANIFEST: &str = "[package]\nname = \"app\"\nversion = \"0.1.0\"\n";

const SERVICES: &[(&str, &str)] = &[
    ("Cargo.toml", MANIFEST),
    ("src/main.rs", "mod console;\nmod printer;\nmod services;\n\nfn main() {}\n"),
    ("src/services/mod.rs", "pub trait LogService {\n    fn log(&self);\n}\n"),
    (
        "src/console.rs",
        "use std::fmt::LogService;\n\npub struct Console;\n\nimpl LogService for Console {\n    fn log(&self) {}\n}\n",
    ),
    (
        "src/printer.rs",
        "use crate::services::LogService;\n\npub struct Printer;\n\nimpl LogService for Printer {\n    fn log(&self) {}\n}\n",
    ),
];

/// Fixture of `is_rust_path_call_reachable_tests` (`J` is `serde_json::Value`).
const PATHS: &[(&str, &str)] = &[
    ("Cargo.toml", "[package]\nname = \"app\"\n\n[dependencies]\nserde_json = \"1\"\n"),
    (
        "src/lib.rs",
        "pub mod caller;\npub struct Thing;\nimpl From<u8> for Thing {\n    fn from(x: u8) -> Thing {\n        Thing\n    }\n}\n",
    ),
    (
        "src/caller.rs",
        "use crate::Thing;\nuse serde_json::Value as J;\nfn f() {\n    let _a = Thing::from(1u8);\n    let _b = J::from(2u8);\n}\n",
    ),
];

/// The project's `impl From<Idi> for String` (fork rust-foreign-impl-calls.test.ts,
/// `rust_receivers_foreign_impl_calls`).
const FOREIGN: &[(&str, &str)] = &[
    ("Cargo.toml", "[package]\nname = \"cli\"\nversion = \"0.1.0\"\n"),
    ("src/main.rs", "mod cli;\nmod windows;\n\nfn main() {}\n"),
    (
        "src/windows.rs",
        "pub enum Idi {\n    Install,\n}\n\nimpl From<Idi> for String {\n    fn from(_e: Idi) -> Self {\n        String::new()\n    }\n}\n\npub fn label() -> String {\n    String::from(Idi::Install)\n}\n",
    ),
    ("src/cli.rs", "pub fn banner() -> String {\n    String::from(\"dx\")\n}\n"),
];

/// A handler module calling `make_handler` through an outside type (`J` is `serde_json::Value`), the project's `Thing`
/// and std's `String`; line 4 is the real `fn make_handler` each fork-shaped candidate stands at.
const HANDLERS: &[(&str, &str)] = &[
    ("Cargo.toml", "[package]\nname = \"app\"\n\n[dependencies]\nserde_json = \"1\"\n"),
    ("src/lib.rs", "pub mod handlers;\npub struct Thing;\n"),
    (
        "src/handlers/mod.rs",
        "use crate::Thing;\nuse serde_json::Value as J;\n\nfn make_handler() {}\n\nfn f() {\n    J::make_handler();\n    Thing::make_handler();\n    String::make_handler();\n}\n",
    ),
];
const HANDLERS_FILE: &str = "src/handlers/mod.rs";

/// `HANDLERS` indexed, plus the fork-shaped resolver input for the call `spelling`: a function node named by the
/// call's whole spelling, as the fork's `getNodesByName(ref.referenceName)` would hand the `_handler` branch, at the
/// real `fn make_handler` (line 4). Returns the context, the kernel's call reference and the candidate's id.
fn handler_candidate(spelling: &str) -> (Indexed, UnresolvedRef, String) {
    let mut ix = index(HANDLERS);
    let mut node = hand_node(NodeKind::Function, spelling, "make_handler", HANDLERS_FILE, Language::Rust, 4);
    node.end_line = 4;
    let id = node.id.clone();
    ix.ctx.add_node(node);
    let call = ix.reference(HANDLERS_FILE, spelling, EdgeKind::Calls);
    (ix, call, id)
}

/// `Foo::new()` returns `Foo`, whose `run_handler` is private to a.rs; b.rs calls it through the factory chain.
const CHAIN: &[(&str, &str)] = &[
    ("Cargo.toml", MANIFEST),
    ("src/main.rs", "mod a;\nmod b;\n\nfn main() {}\n"),
    (
        "src/a.rs",
        "pub struct Foo;\nimpl Foo {\n    pub fn new() -> Self {\n        Foo\n    }\n    fn run_handler(&self) {}\n}\n",
    ),
    ("src/b.rs", "use crate::a::Foo;\npub fn caller() {\n    Foo::new().run_handler()\n}\n"),
];
const CHAIN_NAME: &str = "Foo::new().run_handler";

pub(crate) const CASES: &[crate::Case] = &[
    ("a_supertype_a_use_takes_from_std_never_names_the_project_trait_the_framework_would_pick", || {
        let ix = index(SERVICES);
        let from_std = ix.reference("src/console.rs", "LogService", EdgeKind::Implements);
        assert_eq!(ix.driver(&from_std), None);
        assert!(ix.rust_is_detected());
    }),
    ("a_supertype_a_use_takes_from_the_crate_is_the_project_trait_the_framework_picks", || {
        let ix = index(SERVICES);
        let own = ix.reference("src/printer.rs", "LogService", EdgeKind::Implements);
        assert_eq!(ix.driver(&own).as_deref(), Some("src/services/mod.rs:LogService"));
        assert!(ix.rust_is_detected());
        assert_eq!(ix.framework(&own), Some(("src/services/mod.rs:LogService".to_string(), 0.8)));
    }),
    ("a_call_through_an_outside_type_path_reaches_no_project_impl_for_another_type", || {
        let ix = index(PATHS);
        let outside = ix.reference("src/caller.rs", "J::from", EdgeKind::Calls);
        assert_eq!(ix.driver(&outside), None);
        assert!(ix.rust_is_detected());
        assert_eq!(ix.framework(&outside), None);
    }),
    ("a_call_through_the_project_type_path_reaches_its_impl", || {
        let ix = index(PATHS);
        let own = ix.reference("src/caller.rs", "Thing::from", EdgeKind::Calls);
        let reached = ix.driver(&own).expect("the project impl's `from`");
        assert!(reached.starts_with("src/lib.rs:"), "{reached}");
        assert!(ix.rust_is_detected());
        assert_eq!(ix.framework(&own), None);
    }),
    ("a_std_type_call_with_another_argument_reaches_no_project_impl_on_that_type", || {
        let ix = index(FOREIGN);
        let foreign = ix.reference("src/cli.rs", "String::from", EdgeKind::Calls);
        assert_eq!(ix.driver(&foreign), None);
        assert!(ix.rust_is_detected());
        assert_eq!(ix.framework(&foreign), None);
    }),
    ("a_std_type_call_with_the_project_type_as_argument_reaches_the_project_impl", || {
        let ix = index(FOREIGN);
        let own = ix.reference("src/windows.rs", "String::from", EdgeKind::Calls);
        let reached = ix.driver(&own).expect("the project impl's `from`");
        assert!(reached.starts_with("src/windows.rs:"), "{reached}");
        assert!(ix.rust_is_detected());
    }),
    ("a_framework_candidate_for_an_outside_type_path_call_is_rejected_by_the_path_gate", || {
        let (ix, call, id) = handler_candidate("J::make_handler");
        assert_eq!(ix.framework_id(&call), Some((id, 0.8)));
        assert_eq!(ix.driver_id(&call), None);
        assert!(ix.rust_is_detected());
    }),
    ("a_framework_candidate_for_a_project_type_path_call_passes_the_path_gate", || {
        let (ix, call, id) = handler_candidate("Thing::make_handler");
        assert_eq!(ix.framework_id(&call), Some((id.clone(), 0.8)));
        assert_eq!(ix.driver_id(&call), Some(id));
        assert!(ix.rust_is_detected());
    }),
    // For normally indexed source the foreign-impl gate cannot reject a Rust framework answer. It passes
    // non-Method targets (is_rust_foreign_impl_callable.rs 12–14), and the name rules pick only functions, structs and
    // traits (resolve_rust.rs 19–22). The module rule prefers a Module, else the first node (resolve_rust_module.rs 17):
    // the Rust kernel emits the File first at line 1 (kernel/src/rustlang.rs 172–194), and MemoryContext keeps insertion
    // order (memory_context_add_node.rs 7). The store orders by line and id (nodes_by_file.rs 12–15), so `file:` precedes
    // every `method:` even on line 1 (kernel/src/ids.rs 45–67); another non-Method can precede the File. A hand-made
    // context can list a Method first. This test proves the wiring; the rejection is covered by
    // a_std_type_call_with_another_argument_reaches_no_project_impl_on_that_type. If a framework rule can answer with a
    // Method on normally indexed source, a framework-answer rejection test is owed.
    ("a_framework_function_answer_to_a_std_type_path_call_passes_the_foreign_impl_gate", || {
        let (ix, call, id) = handler_candidate("String::make_handler");
        assert_eq!(ix.framework_id(&call), Some((id.clone(), 0.8)));
        assert_eq!(ix.driver_id(&call), Some(id));
        assert!(ix.rust_is_detected());
    }),
    ("with_no_framework_candidate_the_late_retry_answers_the_chain", || {
        let ix = index(CHAIN);
        let chain = ix.reference("src/b.rs", CHAIN_NAME, EdgeKind::Calls);
        let reached = ix.driver(&chain).expect("the retry's answer");
        assert!(reached.starts_with("src/a.rs:") && reached.ends_with("run_handler"), "{reached}");
        assert!(ix.rust_is_detected());
        assert_eq!(ix.framework(&chain), None);
    }),
    ("a_retained_rust_framework_candidate_keeps_the_late_retry_from_answering", || {
        // The candidate is a function the framework's `_handler` branch finds by the reference's whole name, in the
        // caller's own file (rust.ts 44–55: FUNCTION_KINDS, 0.8), so it is kept below 0.9 and the retry never runs.
        let mut ix = index(CHAIN);
        let decoy = hand_node(NodeKind::Function, CHAIN_NAME, "decoy_handler", "src/b.rs", Language::Rust, 10);
        ix.ctx.add_node(decoy);
        let chain = ix.reference("src/b.rs", CHAIN_NAME, EdgeKind::Calls);
        assert_eq!(ix.driver(&chain).as_deref(), Some("src/b.rs:decoy_handler"));
        assert!(ix.rust_is_detected());
        assert_eq!(ix.framework(&chain), Some(("src/b.rs:decoy_handler".to_string(), 0.8)));
    }),
];
