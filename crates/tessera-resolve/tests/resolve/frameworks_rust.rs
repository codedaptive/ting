//! The Rust framework resolver (fork `src/resolution/frameworks/rust.ts`): Axum and Actix route extraction, the handler
//! line and column, comment handling, the handler, service, struct and module name branches, and the name scope.
//! Ported from `frameworks.test.ts` (1503–1551 and 2249–2284), `rust-route-handler-line.test.ts` (1–130 fixture, 135–208
//! cases), `rust-framework-name-scope.test.ts` (1–90 fixture and cases) and the Rust detection and name branches of
//! the fork's `rust.ts`. Extraction is read from `extract`; the name branches from `resolve` on a context the test
//! writes; the route and scope cases through the driver over the kernel's Rust nodes.
//!
//! The fork's `rustResolver.resolve` Cargo cases at `frameworks.test.ts` 1556–1858 are covered in
//! `frameworks_cargo_patterns.rs`, with the workspace policy they test.

use ::resolve_context_memory::MemoryContext;
use ::resolve_base_model::context::ResolutionContext;
use ::resolve_frameworks::FrameworkRegistry;
use ::resolve_framework_api::FrameworkResolver;
use ::resolve_scope_data::RustMemo;
use ::shared_model::EdgeKind;
use ::shared_model::Language;
use ::shared_model::NodeKind;
use ::shared_model::ReferenceKind;

use crate::frameworks_support::{hand_node, reference, workspace, Project};

const MAIN_RS: &str = "mod actix_app;
mod handlers;
mod keys;
use axum::{routing::{delete, get, post}, Router};
use crate::handlers::used_handler;

pub fn app() -> Router {
    Router::new()
        .route(\"/single\", get(handlers::single_line_handler))
        .route(
            \"/multi\",
            get(handlers::multi_line_handler),
        )
        .route(
            \"/deep\",
            get(
                handlers::deep_line_handler,
            ),
        )
        .route(
            \"/items\",
            get(handlers::list_items)
                .post(handlers::create_item)
                .delete(handlers::delete_item),
        )
        .route(
            \"/used\",
            post(used_handler),
        )
        .route(
            \"/other\",
            get(metrics::render_handler),
        )
        .route(\"/login\", post(handlers::login))
        .route(\"/account\", delete(handlers::delete))
        .route(\"/closure-inline\", get(|| async { cache().get(keys::session_key) }))
        .route(
            \"/closure\",
            get(|| async move {
                cache().get(keys::session_key)
            }),
        )
}
";

const ACTIX_RS: &str = "use actix_web::{web, App};
use crate::handlers;

pub fn actix() {
    App::new()
        .service(
            web::resource(\"/index/with/a/rather/long/path/{id}\")
                .to(handlers::actix_index),
        )
        .service(
            web::resource(\"/user/{id}\")
                .route(
                    web::get()
                        .to(handlers::actix_get_user),
                ),
        )
        .route(
            \"/hey\",
            web::get().to(handlers::actix_hello),
        );
}
";

const HANDLERS_RS: &str = "pub async fn single_line_handler() {}
pub async fn multi_line_handler() {}
pub async fn deep_line_handler() {}
pub async fn list_items() {}
pub async fn create_item() {}
pub async fn delete_item() {}
pub async fn used_handler() {}
pub async fn render_handler() {}
pub async fn login() {}
pub async fn delete() {}
pub async fn actix_index() {}
pub async fn actix_get_user() {}
pub async fn actix_hello() {}
";

fn rust() -> std::sync::Arc<dyn FrameworkResolver> {
    FrameworkRegistry::default()
        .get("rust")
        .expect("the rust resolver")
}

fn extract(file: &str, content: &str) -> ::resolve_framework_api::FrameworkExtractionResult {
    rust().extract(file, content)
}

fn rs(kind: NodeKind, name: &str, file: &str) -> ::shared_model::Node {
    hand_node(kind, name, name, file, Language::Rust, 1)
}

/// The answer the Rust framework gives `name` from `from`: `file:name` and the confidence.
fn rust_answer(name: &str, from: &str, ctx: &MemoryContext) -> Option<(String, f64)> {
    let r = reference("fn:caller", name, ReferenceKind::Edge(EdgeKind::References), Language::Rust, from, 1);
    let found = rust().resolve(&r, ctx, &RustMemo::default())?;
    let node = ctx.get_node_by_id(&found.target_node_id)?;
    Some((format!("{}:{}", node.file_path, node.qualified_name), found.confidence))
}

fn route_project() -> crate::frameworks_support::Built {
    Project::new()
        .disk("Cargo.toml", "[package]\nname = \"repro\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\naxum = \"0.7\"\nactix-web = \"4\"\nmetrics = \"0.23\"\n")
        .src("src/main.rs", MAIN_RS)
        .src("src/actix_app.rs", ACTIX_RS)
        .src("src/handlers/mod.rs", HANDLERS_RS)
        .src("src/keys.rs", "pub fn session_key() -> &'static str { \"s\" }\n")
        .build()
}

pub(crate) mod routes;
pub(crate) mod lookup;
pub(crate) mod chains;
