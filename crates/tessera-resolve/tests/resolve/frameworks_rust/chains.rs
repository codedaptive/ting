use super::*;

pub(crate) const CASES: &[crate::Case] = &[
    ("every_method_of_a_chain_wrapped_over_several_lines_is_linked", || {
        let built = route_project();
        let edges = built.route_edges("src/main.rs");
        for expected in [
            "GET /items -> src/handlers/mod.rs:list_items",
            "POST /items -> src/handlers/mod.rs:create_item",
            "DELETE /items -> src/handlers/mod.rs:delete_item",
        ] {
            assert!(edges.contains(&expected.to_string()), "{expected} is missing from {edges:?}");
        }
    }),
    ("a_wrapped_handler_named_through_a_use_is_linked", || {
        let built = route_project();
        assert!(built.route_edges("src/main.rs").contains(&"POST /used -> src/handlers/mod.rs:used_handler".to_string()));
    }),
    ("a_handler_another_module_names_to_a_same_named_function_is_not_linked", || {
        let built = route_project();
        assert!(built.route_edges("src/main.rs").iter().all(|e| !e.contains("render_handler")));
    }),
    ("a_single_line_route_whose_path_or_method_names_the_handler_is_linked_to_the_handler", || {
        let built = route_project();
        let edges = built.route_edges("src/main.rs");
        assert!(edges.contains(&"POST /login -> src/handlers/mod.rs:login".to_string()));
        assert!(edges.contains(&"DELETE /account -> src/handlers/mod.rs:delete".to_string()));
    }),
    ("a_call_inside_a_closure_handler_is_never_a_route", || {
        let built = route_project();
        assert!(built.route_edges("src/main.rs").iter().all(|e| !e.contains("closure")));
        assert!(built.routes().iter().all(|r| !r.name.contains("closure")));
    }),
    ("an_actix_resource_chain_is_linked_to_its_handlers", || {
        let built = route_project();
        let edges = built.route_edges("src/actix_app.rs");
        assert!(edges.contains(&"ANY /index/with/a/rather/long/path/{id} -> src/handlers/mod.rs:actix_index".to_string()));
        assert!(edges.contains(&"GET /user/{id} -> src/handlers/mod.rs:actix_get_user".to_string()));
        assert!(edges.contains(&"GET /hey -> src/handlers/mod.rs:actix_hello".to_string()));
    }),
    ("an_actix_app_level_route_after_a_service_is_not_read_into_the_resource", || {
        let built = route_project();
        let user: Vec<String> = built
            .route_edges("src/actix_app.rs")
            .into_iter()
            .filter(|e| e.starts_with("GET /user/{id}"))
            .collect();
        assert_eq!(user, ["GET /user/{id} -> src/handlers/mod.rs:actix_get_user"]);
    }),
    ("a_route_stays_on_the_route_line_and_its_reference_on_the_handler_through_the_driver", || {
        let built = route_project();
        let route = built.routes().into_iter().find(|r| r.name == "GET /multi").expect("the multi route");
        // Line 10 of the fixture is the `.route(` that opens the `/multi` route; its handler is on line 12.
        assert_eq!(route.start_line, 10);
        let handler = built.route_handlers("GET /multi");
        assert_eq!(handler.iter().map(|n| n.name.as_str()).collect::<Vec<_>>(), ["multi_line_handler"]);
    }),
    ("a_struct_inside_a_function_is_never_reached_by_a_name_in_another_file", || {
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
    }),
    ("a_file_own_struct_is_the_one_a_bare_name_reaches", || {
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
    }),
    ("rust_route_nodes_are_routes_labelled_rust", || {
        let built = route_project();
        assert!(built.routes().iter().all(|r| r.kind == NodeKind::Route && r.language == Language::Rust));
    }),
];
