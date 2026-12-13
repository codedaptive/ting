use super::*;

pub(crate) const CASES: &[crate::Case] = &[
    ("an_axum_route_with_get_names_the_route_and_its_handler", || {
        let found = extract("main.rs", "let app = Router::new().route(\"/users\", get(list_users));\n");
        assert_eq!(found.nodes[0].name, "GET /users");
        assert_eq!(found.references[0].reference_name, "list_users");
    }),
    ("a_chained_axum_route_has_one_node_and_one_reference_per_method", || {
        let found = extract("main.rs", "let app = Router::new().route(\"/user\", get(get_current_user).put(update_user));\n");
        let names: Vec<&str> = found.nodes.iter().map(|n| n.name.as_str()).collect();
        let refs: Vec<&str> = found.references.iter().map(|r| r.reference_name.as_str()).collect();
        assert_eq!(names, ["GET /user", "PUT /user"]);
        assert_eq!(refs, ["get_current_user", "update_user"]);
    }),
    ("a_multi_line_axum_route_with_a_namespaced_handler_names_the_last_segment", || {
        let found = extract("main.rs", "\nlet app = Router::new()\n    .route(\n        \"/articles/feed\",\n        get(listing::feed_articles),\n    );\n");
        assert_eq!(found.nodes[0].name, "GET /articles/feed");
        assert_eq!(found.references[0].reference_name, "feed_articles");
    }),
    ("an_actix_resource_route_to_a_method_names_the_method_and_its_handler", || {
        let found = extract("main.rs", "App::new().service(web::resource(\"/user/{id}\").route(web::get().to(get_user)))\n");
        assert_eq!(found.nodes[0].name, "GET /user/{id}");
        assert_eq!(found.references[0].reference_name, "get_user");
    }),
    ("an_actix_resource_to_a_handler_with_no_method_is_any", || {
        let found = extract("main.rs", "App::new().service(web::resource(\"/\").to(index))\n");
        assert_eq!(found.nodes[0].name, "ANY /");
        assert_eq!(found.references[0].reference_name, "index");
    }),
    ("an_actix_app_level_route_builder_names_its_method_and_handler", || {
        let found = extract("main.rs", "App::new().route(\"/health\", web::get().to(health_check))\n");
        assert_eq!(found.nodes[0].name, "GET /health");
        assert_eq!(found.references[0].reference_name, "health_check");
    }),
    ("rust_skips_line_and_nested_block_commented_routes", || {
        let found = extract(
            "main.rs",
            "\n// .route(\"/fake\", get(fake_handler))\n/* outer /* inner .route(\"/inner-fake\", get(x)) */ still .route(\"/outer-fake\", get(y)) */\nlet app = Router::new().route(\"/real\", get(list_users));\n",
        );
        let names: Vec<&str> = found.nodes.iter().map(|n| n.name.as_str()).collect();
        assert_eq!(names, ["GET /real"]);
        assert_eq!(found.references[0].reference_name, "list_users");
    }),
    ("a_rustfmt_wrapped_route_keeps_its_node_on_the_route_line_and_its_reference_on_the_handler", || {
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
    }),
    ("a_handler_column_counts_utf16_units_of_the_original_text_past_a_blanked_comment", || {
        // `/* 🙂 */` is blanked for the scan; the column is still read off the original line, where the emoji is two units.
        let found = extract("main.rs", "let app = Router::new().route(\"/x\", get(/* 🙂 */ list_users));\n");
        let reference = found.references.iter().find(|r| r.reference_name == "list_users").expect("the handler");
        assert_eq!(reference.column, 49);
        assert_eq!(reference.line, 1);
    }),
    ("rust_is_detected_by_a_root_cargo_manifest", || {
        let mut ctx = MemoryContext::default();
        ctx.add_disk_file("Cargo.toml", "[package]\nname = \"repro\"\n");
        assert_eq!(rust().detect(&ctx), Ok(true));
    }),
    ("rust_is_not_detected_by_a_member_manifest_alone", || {
        let mut ctx = MemoryContext::default();
        ctx.add_disk_file("crates/x/Cargo.toml", "[package]\nname = \"x\"\n");
        assert_eq!(rust().detect(&ctx), Ok(false));
    }),
    ("a_handler_suffix_resolves_a_function_in_the_same_file_at_point_eight", || {
        let mut ctx = MemoryContext::default();
        ctx.add_file("src/handlers/mod.rs", "pub fn user_handler() {}\n");
        ctx.add_node(rs(NodeKind::Function, "user_handler", "src/handlers/mod.rs"));
        assert_eq!(
            rust_answer("user_handler", "src/handlers/mod.rs", &ctx),
            Some(("src/handlers/mod.rs:user_handler".into(), 0.8))
        );
    }),
];
