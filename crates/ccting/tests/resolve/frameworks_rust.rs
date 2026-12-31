// codechi:test rit
//! The Rust framework resolver (fork `src/resolution/frameworks/rust.ts`): Axum and Actix route extraction, the handler
//! line and column, comment handling, the handler, service, struct and module name branches, and the name scope.
//! Ported from `frameworks.test.ts` (1503–1551 and 2249–2284), `rust-route-handler-line.test.ts` (1–130 fixture, 135–208
//! cases), `rust-framework-name-scope.test.ts` (1–90 fixture and cases) and the Rust detection and name branches of
//! the fork's `rust.ts`. Extraction is read from `extract`; the name branches from `resolve` on a context the test
//! writes; the route and scope cases through the driver over the kernel's Rust nodes.
//!
//! The fork's `rustResolver.resolve` Cargo cases at `frameworks.test.ts` 1556–1858 are covered in
//! `frameworks_cargo_patterns.rs`, with the workspace policy they test.

use ::resolve_base::context::MemoryContext;
use ::resolve_base::context::ResolutionContext;
use ::resolve::frameworks::FrameworkRegistry;
use ::resolve::frameworks::FrameworkResolver;
use ::resolve::rust::RustMemo;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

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

fn extract(file: &str, content: &str) -> ::resolve::frameworks::FrameworkExtractionResult {
    rust().extract(file, content)
}

fn rs(kind: NodeKind, name: &str, file: &str) -> ::shared::Node {
    hand_node(kind, name, name, file, Language::Rust, 1)
}

/// The answer the Rust framework gives `name` from `from`: `file:name` and the confidence.
fn rust_answer(name: &str, from: &str, ctx: &MemoryContext) -> Option<(String, f64)> {
    let r = reference("fn:caller", name, ReferenceKind::Edge(EdgeKind::References), Language::Rust, from, 1);
    let found = rust().resolve(&r, ctx, &RustMemo::default())?;
    let node = ctx.get_node_by_id(&found.target_node_id)?;
    Some((format!("{}:{}", node.file_path, node.qualified_name), found.confidence))
}

#[test]
fn an_axum_route_with_get_names_the_route_and_its_handler() {
    let found = extract("main.rs", "let app = Router::new().route(\"/users\", get(list_users));\n");
    assert_eq!(found.nodes[0].name, "GET /users");
    assert_eq!(found.references[0].reference_name, "list_users");
}

#[test]
fn a_chained_axum_route_has_one_node_and_one_reference_per_method() {
    let found = extract("main.rs", "let app = Router::new().route(\"/user\", get(get_current_user).put(update_user));\n");
    let names: Vec<&str> = found.nodes.iter().map(|n| n.name.as_str()).collect();
    let refs: Vec<&str> = found.references.iter().map(|r| r.reference_name.as_str()).collect();
    assert_eq!(names, ["GET /user", "PUT /user"]);
    assert_eq!(refs, ["get_current_user", "update_user"]);
}

#[test]
fn a_multi_line_axum_route_with_a_namespaced_handler_names_the_last_segment() {
    let found = extract("main.rs", "\nlet app = Router::new()\n    .route(\n        \"/articles/feed\",\n        get(listing::feed_articles),\n    );\n");
    assert_eq!(found.nodes[0].name, "GET /articles/feed");
    assert_eq!(found.references[0].reference_name, "feed_articles");
}

#[test]
fn an_actix_resource_route_to_a_method_names_the_method_and_its_handler() {
    let found = extract("main.rs", "App::new().service(web::resource(\"/user/{id}\").route(web::get().to(get_user)))\n");
    assert_eq!(found.nodes[0].name, "GET /user/{id}");
    assert_eq!(found.references[0].reference_name, "get_user");
}

#[test]
fn an_actix_resource_to_a_handler_with_no_method_is_any() {
    let found = extract("main.rs", "App::new().service(web::resource(\"/\").to(index))\n");
    assert_eq!(found.nodes[0].name, "ANY /");
    assert_eq!(found.references[0].reference_name, "index");
}

#[test]
fn an_actix_app_level_route_builder_names_its_method_and_handler() {
    let found = extract("main.rs", "App::new().route(\"/health\", web::get().to(health_check))\n");
    assert_eq!(found.nodes[0].name, "GET /health");
    assert_eq!(found.references[0].reference_name, "health_check");
}

#[test]
fn rust_skips_line_and_nested_block_commented_routes() {
    let found = extract(
        "main.rs",
        "\n// .route(\"/fake\", get(fake_handler))\n/* outer /* inner .route(\"/inner-fake\", get(x)) */ still .route(\"/outer-fake\", get(y)) */\nlet app = Router::new().route(\"/real\", get(list_users));\n",
    );
    let names: Vec<&str> = found.nodes.iter().map(|n| n.name.as_str()).collect();
    assert_eq!(names, ["GET /real"]);
    assert_eq!(found.references[0].reference_name, "list_users");
}

#[test]
fn a_rustfmt_wrapped_route_keeps_its_node_on_the_route_line_and_its_reference_on_the_handler() {
    let source = "let app = Router::new()\n    .route(\n        \"/multi\",\n        get(handlers::multi_line_handler),\n    );\n";
    let found = extract("src/main.rs", source);
    assert_eq!(found.nodes[0].start_line, 2);
    let reference = found
        .references
        .iter()
        .find(|r| r.reference_name == "multi_line_handler")
        .expect("the handler reference");
    assert_eq!(reference.line, 4);
    assert_eq!(reference.column, 22);
}

#[test]
fn a_handler_column_counts_utf16_units_of_the_original_text_past_a_blanked_comment() {
    // `/* 🙂 */` is blanked for the scan; the column is still read off the original line, where the emoji is two units.
    let found = extract("main.rs", "let app = Router::new().route(\"/x\", get(/* 🙂 */ list_users));\n");
    let reference = found.references.iter().find(|r| r.reference_name == "list_users").expect("the handler");
    assert_eq!(reference.column, 49);
    assert_eq!(reference.line, 1);
}

#[test]
fn rust_is_detected_by_a_root_cargo_manifest() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("Cargo.toml", "[package]\nname = \"repro\"\n");
    assert_eq!(rust().detect(&ctx), Ok(true));
}

#[test]
fn rust_is_not_detected_by_a_member_manifest_alone() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("crates/x/Cargo.toml", "[package]\nname = \"x\"\n");
    assert_eq!(rust().detect(&ctx), Ok(false));
}

#[test]
fn a_handler_suffix_resolves_a_function_in_the_same_file_at_point_eight() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/handlers/mod.rs", "pub fn user_handler() {}\n");
    ctx.add_node(rs(NodeKind::Function, "user_handler", "src/handlers/mod.rs"));
    assert_eq!(
        rust_answer("user_handler", "src/handlers/mod.rs", &ctx),
        Some(("src/handlers/mod.rs:user_handler".into(), 0.8))
    );
}

#[test]
fn a_handle_prefix_resolves_a_function_in_the_same_file_at_point_eight() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/handlers/mod.rs", "pub fn handle_login() {}\n");
    ctx.add_node(rs(NodeKind::Function, "handle_login", "src/handlers/mod.rs"));
    assert_eq!(
        rust_answer("handle_login", "src/handlers/mod.rs", &ctx),
        Some(("src/handlers/mod.rs:handle_login".into(), 0.8))
    );
}

#[test]
fn a_service_suffix_resolves_a_struct_at_point_eight() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/services/users.rs", "pub struct UserService;\n");
    ctx.add_node(rs(NodeKind::Struct, "UserService", "src/services/users.rs"));
    assert_eq!(
        rust_answer("UserService", "src/services/users.rs", &ctx),
        Some(("src/services/users.rs:UserService".into(), 0.8))
    );
}

#[test]
fn a_pascal_name_resolves_a_struct_in_a_models_folder_at_point_seven() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/models/account.rs", "pub struct Account;\n");
    ctx.add_node(rs(NodeKind::Struct, "Account", "src/models/account.rs"));
    assert_eq!(
        rust_answer("Account", "src/models/account.rs", &ctx),
        Some(("src/models/account.rs:Account".into(), 0.7))
    );
}

#[test]
fn a_workspace_crate_name_resolves_to_its_library_at_point_nine_five() {
    let ctx = workspace("members = [\"crates/mytool-core\"]", &[("crates/mytool-core", "mytool-core")]);
    assert_eq!(
        rust_answer("mytool_core", "crates/mytool-fetcher/src/main.rs", &ctx),
        Some(("crates/mytool-core/src/lib.rs:mytool_core".into(), 0.95))
    );
}

#[test]
fn a_local_src_file_of_the_name_beats_a_workspace_crate_at_point_six() {
    let mut ctx = workspace("members = [\"crates/net\"]", &[("crates/net", "net")]);
    ctx.add_disk_file("src/net.rs", "pub fn x() {}\n");
    ctx.add_node(rs(NodeKind::Module, "net", "src/net.rs"));
    assert_eq!(rust_answer("net", "src/main.rs", &ctx), Some(("src/net.rs:net".into(), 0.6)));
}

#[test]
fn a_local_mod_rs_of_the_name_is_read_when_there_is_no_name_rs() {
    let mut ctx = workspace("members = [\"crates/net\"]", &[("crates/net", "net")]);
    ctx.add_disk_file("src/net/mod.rs", "pub fn x() {}\n");
    ctx.add_node(rs(NodeKind::Module, "net", "src/net/mod.rs"));
    assert_eq!(rust_answer("net", "src/main.rs", &ctx), Some(("src/net/mod.rs:net".into(), 0.6)));
}

#[test]
fn a_module_file_with_no_module_node_answers_with_its_first_node_in_index_order() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("src/net.rs", "pub fn a() {}\npub fn b() {}\n");
    ctx.add_node(hand_node(NodeKind::Function, "a", "a", "src/net.rs", Language::Rust, 3));
    ctx.add_node(hand_node(NodeKind::Function, "b", "b", "src/net.rs", Language::Rust, 1));
    assert_eq!(rust_answer("net", "src/main.rs", &ctx), Some(("src/net.rs:a".into(), 0.6)));
}

#[test]
fn a_module_name_is_lower_case_letters_and_underscores_only() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("src/my-tool.rs", "pub fn x() {}\n");
    ctx.add_node(rs(NodeKind::Module, "my-tool", "src/my-tool.rs"));
    assert_eq!(rust_answer("my-tool", "src/main.rs", &ctx), None);
}

#[test]
fn a_framework_answer_never_reaches_a_struct_declared_inside_a_function_body() {
    // The fork's `Uri`: a struct a routing test declares inside its own function, reached only by its bare name there.
    // The fork indexes the enclosing function too (rust-framework-name-scope.test.ts 25-28 and 59, `CodeGraph.init`
    // with `index: true`), and `is_lexically_reachable` reads the body's lines from that function's node, so it is here.
    let mut ctx = MemoryContext::default();
    ctx.add_file("crates/web/src/routing/tests.rs", "fn outer_middleware_still_see_whole_url() {\n    struct Uri;\n    let _ = Uri;\n}\n");
    let mut outer = hand_node(NodeKind::Function, "outer_middleware_still_see_whole_url", "outer_middleware_still_see_whole_url", "crates/web/src/routing/tests.rs", Language::Rust, 1);
    outer.end_line = 4;
    ctx.add_node(outer);
    ctx.add_node(hand_node(NodeKind::Struct, "Uri", "outer_middleware_still_see_whole_url::Uri", "crates/web/src/routing/tests.rs", Language::Rust, 2));
    assert_eq!(rust_answer("Uri", "examples/tls/src/main.rs", &ctx), None);
}

#[test]
fn a_route_handler_is_linked_to_its_route_on_a_single_line() {
    let built = route_project();
    assert!(built.route_edges("src/main.rs").contains(&"GET /single -> src/handlers/mod.rs:single_line_handler".to_string()));
}

#[test]
fn a_rustfmt_wrapped_route_is_linked_to_its_handler() {
    let built = route_project();
    assert!(built.route_edges("src/main.rs").contains(&"GET /multi -> src/handlers/mod.rs:multi_line_handler".to_string()));
}

#[test]
fn a_handler_wrapped_below_its_method_router_is_linked_too() {
    let built = route_project();
    assert!(built.route_edges("src/main.rs").contains(&"GET /deep -> src/handlers/mod.rs:deep_line_handler".to_string()));
}

#[test]
fn every_method_of_a_chain_wrapped_over_several_lines_is_linked() {
    let built = route_project();
    let edges = built.route_edges("src/main.rs");
    for expected in [
        "GET /items -> src/handlers/mod.rs:list_items",
        "POST /items -> src/handlers/mod.rs:create_item",
        "DELETE /items -> src/handlers/mod.rs:delete_item",
    ] {
        assert!(edges.contains(&expected.to_string()), "{expected} is missing from {edges:?}");
    }
}

#[test]
fn a_wrapped_handler_named_through_a_use_is_linked() {
    let built = route_project();
    assert!(built.route_edges("src/main.rs").contains(&"POST /used -> src/handlers/mod.rs:used_handler".to_string()));
}

#[test]
fn a_handler_another_module_names_to_a_same_named_function_is_not_linked() {
    let built = route_project();
    assert!(built.route_edges("src/main.rs").iter().all(|e| !e.contains("render_handler")));
}

#[test]
fn a_single_line_route_whose_path_or_method_names_the_handler_is_linked_to_the_handler() {
    let built = route_project();
    let edges = built.route_edges("src/main.rs");
    assert!(edges.contains(&"POST /login -> src/handlers/mod.rs:login".to_string()));
    assert!(edges.contains(&"DELETE /account -> src/handlers/mod.rs:delete".to_string()));
}

#[test]
fn a_call_inside_a_closure_handler_is_never_a_route() {
    let built = route_project();
    assert!(built.route_edges("src/main.rs").iter().all(|e| !e.contains("closure")));
    assert!(built.routes().iter().all(|r| !r.name.contains("closure")));
}

#[test]
fn an_actix_resource_chain_is_linked_to_its_handlers() {
    let built = route_project();
    let edges = built.route_edges("src/actix_app.rs");
    assert!(edges.contains(&"ANY /index/with/a/rather/long/path/{id} -> src/handlers/mod.rs:actix_index".to_string()));
    assert!(edges.contains(&"GET /user/{id} -> src/handlers/mod.rs:actix_get_user".to_string()));
    assert!(edges.contains(&"GET /hey -> src/handlers/mod.rs:actix_hello".to_string()));
}

#[test]
fn an_actix_app_level_route_after_a_service_is_not_read_into_the_resource() {
    let built = route_project();
    let user: Vec<String> = built
        .route_edges("src/actix_app.rs")
        .into_iter()
        .filter(|e| e.starts_with("GET /user/{id}"))
        .collect();
    assert_eq!(user, ["GET /user/{id} -> src/handlers/mod.rs:actix_get_user"]);
}

#[test]
fn a_route_stays_on_the_route_line_and_its_reference_on_the_handler_through_the_driver() {
    let built = route_project();
    let route = built.routes().into_iter().find(|r| r.name == "GET /multi").expect("the multi route");
    // Line 10 of the fixture is the `.route(` that opens the `/multi` route; its handler is on line 12.
    assert_eq!(route.start_line, 10);
    let handler = built.route_handlers("GET /multi");
    assert_eq!(handler.iter().map(|n| n.name.as_str()).collect::<Vec<_>>(), ["multi_line_handler"]);
}

#[test]
fn a_struct_inside_a_function_is_never_reached_by_a_name_in_another_file() {
    let built = Project::new()
        .disk("Cargo.toml", "[workspace]\nmembers = [\"crates/web\", \"examples/tls\"]\n")
        .disk("crates/web/Cargo.toml", "[package]\nname = \"web\"\n")
        .disk("examples/tls/Cargo.toml", "[package]\nname = \"example-tls\"\n")
        .src("crates/web/src/lib.rs", "pub mod http;\n")
        .src("crates/web/src/http.rs", "pub use ::http::Uri;\n")
        .src("crates/web/src/routing/tests.rs", "fn outer_middleware_still_see_whole_url() {\n    struct Uri;\n    let _ = Uri;\n}\n")
        .src("examples/tls/src/main.rs", "use web::http::Uri;\n\nfn make_https(uri: Uri, port: u16) -> Uri {\n    uri\n}\n")
        .build();
    let reached: Vec<String> = built
        .edges_from("make_https")
        .into_iter()
        .filter_map(|e| built.node(&e.target))
        .map(|n| n.file_path.clone())
        .collect();
    assert!(reached.iter().all(|f| f != "crates/web/src/routing/tests.rs"), "{reached:?}");
}

#[test]
fn a_file_own_struct_is_the_one_a_bare_name_reaches() {
    let built = Project::new()
        .disk("Cargo.toml", "[workspace]\nmembers = [\"crates/core\", \"crates/globset\"]\n")
        .disk("crates/core/Cargo.toml", "[package]\nname = \"rg-core\"\n")
        .disk("crates/globset/Cargo.toml", "[package]\nname = \"globset\"\n")
        .src("crates/core/src/flags/defs.rs", "pub struct Glob;\n\npub fn glob_flag() -> Glob {\n    Glob\n}\n")
        .src("crates/globset/src/glob.rs", "pub struct Glob {\n    glob: String,\n}\n\nimpl Glob {\n    pub fn new(glob: &str) -> Result<Glob, ()> {\n        Ok(Glob { glob: glob.to_string() })\n    }\n}\n")
        .build();
    let reached: Vec<String> = built
        .edges_from("new")
        .into_iter()
        .filter_map(|e| built.node(&e.target))
        .filter(|n| n.name == "Glob")
        .map(|n| n.file_path.clone())
        .collect();
    assert!(!reached.is_empty());
    assert!(reached.iter().all(|f| f == "crates/globset/src/glob.rs"), "{reached:?}");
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

#[test]
fn rust_route_nodes_are_routes_labelled_rust() {
    let built = route_project();
    assert!(built.routes().iter().all(|r| r.kind == NodeKind::Route && r.language == Language::Rust));
}
