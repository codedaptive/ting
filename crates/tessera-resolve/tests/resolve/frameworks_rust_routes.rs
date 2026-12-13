//! More of the Rust framework resolver (fork `src/resolution/frameworks/rust.ts`) beside `frameworks_rust`: the Actix and
//! Rocket attribute routes (`#[get("/x")]` and the `fn` after it, lines 118–157), every static field of a route node and
//! of its reference, the extraction's `.rs` guard (line 105), the module branch's node preference and the workspace
//! `src/main.rs` fallback (`resolveModule`, lines 340–363; `frameworks.test.ts` 1623–1684), the `Repository` suffix over
//! traits and structs (`SERVICE_KINDS`, `SERVICE_DIRS`, lines 57–68, 301 and 305), and a Rust route written through the
//! store path (`frameworks_support::store_run`) with its edge to the handler.

use std::sync::Arc;

use ::resolve_base::context::MemoryContext;
use ::resolve_framework_api::FrameworkExtractionResult;
use ::resolve_frameworks::FrameworkRegistry;
use ::resolve_framework_api::FrameworkResolver;
use ::resolve_rust_context::RustMemo;
use ::shared_model::EdgeKind;
use ::shared_model::Language;
use ::shared_model::NodeKind;
use ::shared_model::ReferenceKind;

use crate::frameworks_support::{hand_node, reference, store_run};

fn rust() -> Arc<dyn FrameworkResolver> {
    FrameworkRegistry::default().get("rust").expect("the rust resolver")
}

fn extract(file: &str, content: &str) -> FrameworkExtractionResult {
    rust().extract(file, content)
}

/// The id and confidence the Rust framework answers `name` with, from `from`.
fn answer(ctx: &MemoryContext, name: &str, from: &str) -> Option<(String, f64)> {
    let r = reference("fn:caller", name, ReferenceKind::Edge(EdgeKind::References), Language::Rust, from, 1);
    rust().resolve(&r, ctx, &RustMemo::default()).map(|a| (a.target_node_id, a.confidence))
}

/// A one-member workspace, `crates/mytool-runner`, with a module node in each of `files` (`src/lib.rs`, `src/main.rs`).
fn runner(files: &[&str]) -> (MemoryContext, Vec<String>) {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("Cargo.toml", "\n[workspace]\nmembers = [\n  \"crates/mytool-runner\",\n]\n");
    ctx.add_disk_file("crates/mytool-runner/Cargo.toml", "\n[package]\nname = \"mytool-runner\"\nversion = \"0.1.0\"\n");
    let mut ids = Vec::new();
    for file in files {
        let path = format!("crates/mytool-runner/{file}");
        ctx.add_disk_file(&path, "fn main() {}\n");
        let node = hand_node(NodeKind::Module, "mytool_runner", &format!("{path}::mytool_runner"), &path, Language::Rust, 1);
        ids.push(node.id.clone());
        ctx.add_node(node);
    }
    (ctx, ids)
}

pub(crate) const CASES: &[crate::Case] = &[
    ("an_attribute_route_names_the_route_and_the_function_after_it", || {
        let found = extract(
            "src/api.rs",
            "#[get(\"/users\")]\nasync fn list_users() {}\n\n#[post(\"/items\", data = \"<item>\")]\npub fn create(item: Item) {}\n",
        );
        let names: Vec<&str> = found.nodes.iter().map(|n| n.name.as_str()).collect();
        let refs: Vec<&str> = found.references.iter().map(|r| r.reference_name.as_str()).collect();
        assert_eq!(names, ["GET /users", "POST /items"]);
        assert_eq!(refs, ["list_users", "create"]);
    }),
    ("an_attribute_route_with_no_function_after_it_has_a_node_and_no_reference", || {
        // rust.ts 143–144: the reference is made only when a `fn` follows the attribute.
        let found = extract("src/api.rs", "#[get(\"/users\")]\nstruct NotAHandler;\n");
        assert_eq!(found.nodes.iter().map(|n| n.name.as_str()).collect::<Vec<_>>(), ["GET /users"]);
        assert!(found.references.is_empty());
    }),
    ("an_attribute_route_node_and_its_reference_carry_every_static_field", || {
        // rust.ts 126–155: the end column is the attribute's length (`#[get("/x")]`, 12), the reference sits on the
        // attribute's line at column 0.
        let found = extract("src/api.rs", "\n#[get(\"/x\")]\nasync fn show_x() {}\n");
        let node = &found.nodes[0];
        assert_eq!(node.id, "route:src/api.rs:2:GET:/x");
        assert_eq!(node.kind, NodeKind::Route);
        assert_eq!(node.name, "GET /x");
        assert_eq!(node.qualified_name, "src/api.rs::route:/x");
        assert_eq!(node.file_path, "src/api.rs");
        assert_eq!((node.start_line, node.end_line), (2, 2));
        assert_eq!((node.start_column, node.end_column), (0, 12));
        assert_eq!(node.language, Language::Rust);
        let r = &found.references[0];
        assert_eq!(r.from_node_id, node.id);
        assert_eq!(r.reference_name, "show_x");
        assert_eq!(r.reference_kind, ReferenceKind::Edge(EdgeKind::References));
        assert_eq!((r.line, r.column), (2, 0));
        assert_eq!(r.file_path, "src/api.rs");
        assert_eq!(r.language, Language::Rust);
    }),
    ("an_axum_route_node_and_its_reference_carry_every_static_field", || {
        // rust.ts 192–216: an Axum node's end column is 0; its reference is where the handler's name is written
        // (`let app = Router::new().route("/users", get(` is 44 units).
        let found = extract("src/main.rs", "let app = Router::new().route(\"/users\", get(list_users));\n");
        let node = &found.nodes[0];
        assert_eq!(node.id, "route:src/main.rs:1:GET:/users");
        assert_eq!(node.kind, NodeKind::Route);
        assert_eq!(node.name, "GET /users");
        assert_eq!(node.qualified_name, "src/main.rs::route:/users");
        assert_eq!(node.file_path, "src/main.rs");
        assert_eq!((node.start_line, node.end_line), (1, 1));
        assert_eq!((node.start_column, node.end_column), (0, 0));
        assert_eq!(node.language, Language::Rust);
        let r = &found.references[0];
        assert_eq!(r.from_node_id, node.id);
        assert_eq!(r.reference_name, "list_users");
        assert_eq!(r.reference_kind, ReferenceKind::Edge(EdgeKind::References));
        assert_eq!((r.line, r.column), (1, 44));
        assert_eq!(r.file_path, "src/main.rs");
        assert_eq!(r.language, Language::Rust);
    }),
    ("a_file_that_is_not_rust_source_extracts_nothing", || {
        let source = "let app = Router::new().route(\"/users\", get(list_users));\n#[get(\"/x\")]\nfn show_x() {}\n";
        let other = extract("src/main.py", source);
        assert!(other.nodes.is_empty() && other.references.is_empty());
        assert_eq!(extract("src/main.rs", source).nodes.len(), 2);
    }),
    ("a_module_file_answers_with_its_module_node_before_an_earlier_node", || {
        // rust.ts 358–360: the module node is preferred; the first node only when there is none.
        let mut ctx = MemoryContext::default();
        ctx.add_disk_file("src/net.rs", "pub fn a() {}\n");
        ctx.add_node(hand_node(NodeKind::Function, "a", "a", "src/net.rs", Language::Rust, 1));
        let module = hand_node(NodeKind::Module, "net", "net", "src/net.rs", Language::Rust, 5);
        let id = module.id.clone();
        ctx.add_node(module);
        assert_eq!(answer(&ctx, "net", "src/main.rs"), Some((id, 0.6)));
    }),
    ("a_workspace_crate_with_only_a_main_rs_answers_with_it_at_point_nine_five", || {
        // frameworks.test.ts 1623–1684.
        let (ctx, ids) = runner(&["src/main.rs"]);
        assert_eq!(answer(&ctx, "mytool_runner", "crates/mytool-runner/src/main.rs"), Some((ids[0].clone(), 0.95)));
    }),
    ("a_workspace_crate_library_comes_before_its_main_rs", || {
        // rust.ts 346–348: `{crate}/src/lib.rs` is read before `{crate}/src/main.rs`.
        let (ctx, ids) = runner(&["src/main.rs", "src/lib.rs"]);
        assert_eq!(answer(&ctx, "mytool_runner", "src/app.rs"), Some((ids[1].clone(), 0.95)));
    }),
    ("a_repository_suffix_resolves_a_trait_at_point_eight", || {
        let mut ctx = MemoryContext::default();
        ctx.add_file("src/repository/user.rs", "pub trait UserRepository {}\n");
        let node = hand_node(NodeKind::Trait, "UserRepository", "UserRepository", "src/repository/user.rs", Language::Rust, 1);
        let id = node.id.clone();
        ctx.add_node(node);
        assert_eq!(answer(&ctx, "UserRepository", "src/repository/user.rs"), Some((id, 0.8)));
    }),
    ("a_repository_suffix_resolves_a_struct_at_point_eight", || {
        let mut ctx = MemoryContext::default();
        ctx.add_file("src/domain/order.rs", "pub struct OrderRepository;\n");
        let node = hand_node(NodeKind::Struct, "OrderRepository", "OrderRepository", "src/domain/order.rs", Language::Rust, 1);
        let id = node.id.clone();
        ctx.add_node(node);
        assert_eq!(answer(&ctx, "OrderRepository", "src/domain/order.rs"), Some((id, 0.8)));
    }),
    ("a_repository_suffixed_function_is_neither_a_service_nor_a_struct", || {
        // rust.ts 305 and 306: `SERVICE_KINDS` and `STRUCT_KINDS` hold no function, so no branch answers.
        let mut ctx = MemoryContext::default();
        ctx.add_file("src/repository/audit.rs", "pub fn AuditRepository() {}\n");
        ctx.add_node(hand_node(NodeKind::Function, "AuditRepository", "AuditRepository", "src/repository/audit.rs", Language::Rust, 1));
        assert_eq!(answer(&ctx, "AuditRepository", "src/repository/audit.rs"), None);
    }),
    ("rit_a_rust_route_written_through_the_store_keeps_its_node_and_its_edge_to_the_handler", || {
        let stored = store_run(
            &[
                (
                    "src/main.rs",
                    "mod handlers;\nuse axum::{routing::get, Router};\n\npub fn app() -> Router {\n    Router::new().route(\"/users\", get(handlers::list_users))\n}\n",
                ),
                ("src/handlers/mod.rs", "pub async fn list_users() {}\n"),
            ],
            &[("Cargo.toml", "[package]\nname = \"repro\"\nversion = \"0.1.0\"\n", Language::Unknown, Vec::new())],
        );
        let route = stored
            .nodes
            .iter()
            .find(|n| n.kind == NodeKind::Route)
            .expect("the stored route");
        assert_eq!((route.id.as_str(), route.name.as_str()), ("route:src/main.rs:5:GET:/users", "GET /users"));
        assert_eq!((route.file_path.as_str(), route.language), ("src/main.rs", Language::Rust));
        let handler = stored
            .nodes
            .iter()
            .find(|n| n.name == "list_users" && n.file_path == "src/handlers/mod.rs")
            .expect("the handler");
        assert!(
            stored
                .edges
                .iter()
                .any(|e| e.source == route.id && e.target == handler.id && e.kind == EdgeKind::References),
            "{:?}",
            stored.edges
        );
    }),
];
