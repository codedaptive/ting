use super::*;

pub(crate) const CASES: &[crate::Case] = &[
    ("a_handle_prefix_resolves_a_function_in_the_same_file_at_point_eight", || {
        let mut ctx = MemoryContext::default();
        ctx.add_file("src/handlers/mod.rs", "pub fn handle_login() {}\n");
        ctx.add_node(rs(NodeKind::Function, "handle_login", "src/handlers/mod.rs"));
        assert_eq!(
            rust_answer("handle_login", "src/handlers/mod.rs", &ctx),
            Some(("src/handlers/mod.rs:handle_login".into(), 0.8))
        );
    }),
    ("a_service_suffix_resolves_a_struct_at_point_eight", || {
        let mut ctx = MemoryContext::default();
        ctx.add_file("src/services/users.rs", "pub struct UserService;\n");
        ctx.add_node(rs(NodeKind::Struct, "UserService", "src/services/users.rs"));
        assert_eq!(
            rust_answer("UserService", "src/services/users.rs", &ctx),
            Some(("src/services/users.rs:UserService".into(), 0.8))
        );
    }),
    ("a_pascal_name_resolves_a_struct_in_a_models_folder_at_point_seven", || {
        let mut ctx = MemoryContext::default();
        ctx.add_file("src/models/account.rs", "pub struct Account;\n");
        ctx.add_node(rs(NodeKind::Struct, "Account", "src/models/account.rs"));
        assert_eq!(
            rust_answer("Account", "src/models/account.rs", &ctx),
            Some(("src/models/account.rs:Account".into(), 0.7))
        );
    }),
    ("a_workspace_crate_name_resolves_to_its_library_at_point_nine_five", || {
        let ctx = workspace("members = [\"crates/mytool-core\"]", &[("crates/mytool-core", "mytool-core")]);
        assert_eq!(
            rust_answer("mytool_core", "crates/mytool-fetcher/src/main.rs", &ctx),
            Some(("crates/mytool-core/src/lib.rs:mytool_core".into(), 0.95))
        );
    }),
    ("a_local_src_file_of_the_name_beats_a_workspace_crate_at_point_six", || {
        let mut ctx = workspace("members = [\"crates/net\"]", &[("crates/net", "net")]);
        ctx.add_disk_file("src/net.rs", "pub fn x() {}\n");
        ctx.add_node(rs(NodeKind::Module, "net", "src/net.rs"));
        assert_eq!(rust_answer("net", "src/main.rs", &ctx), Some(("src/net.rs:net".into(), 0.6)));
    }),
    ("a_local_mod_rs_of_the_name_is_read_when_there_is_no_name_rs", || {
        let mut ctx = workspace("members = [\"crates/net\"]", &[("crates/net", "net")]);
        ctx.add_disk_file("src/net/mod.rs", "pub fn x() {}\n");
        ctx.add_node(rs(NodeKind::Module, "net", "src/net/mod.rs"));
        assert_eq!(rust_answer("net", "src/main.rs", &ctx), Some(("src/net/mod.rs:net".into(), 0.6)));
    }),
    ("a_module_file_with_no_module_node_answers_with_its_first_node_in_index_order", || {
        let mut ctx = MemoryContext::default();
        ctx.add_disk_file("src/net.rs", "pub fn a() {}\npub fn b() {}\n");
        ctx.add_node(hand_node(NodeKind::Function, "a", "a", "src/net.rs", Language::Rust, 3));
        ctx.add_node(hand_node(NodeKind::Function, "b", "b", "src/net.rs", Language::Rust, 1));
        assert_eq!(rust_answer("net", "src/main.rs", &ctx), Some(("src/net.rs:a".into(), 0.6)));
    }),
    ("a_module_name_is_lower_case_letters_and_underscores_only", || {
        let mut ctx = MemoryContext::default();
        ctx.add_disk_file("src/my-tool.rs", "pub fn x() {}\n");
        ctx.add_node(rs(NodeKind::Module, "my-tool", "src/my-tool.rs"));
        assert_eq!(rust_answer("my-tool", "src/main.rs", &ctx), None);
    }),
    ("a_framework_answer_never_reaches_a_struct_declared_inside_a_function_body", || {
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
    }),
    ("a_route_handler_is_linked_to_its_route_on_a_single_line", || {
        let built = route_project();
        assert!(built.route_edges("src/main.rs").contains(&"GET /single -> src/handlers/mod.rs:single_line_handler".to_string()));
    }),
    ("a_rustfmt_wrapped_route_is_linked_to_its_handler", || {
        let built = route_project();
        assert!(built.route_edges("src/main.rs").contains(&"GET /multi -> src/handlers/mod.rs:multi_line_handler".to_string()));
    }),
    ("a_handler_wrapped_below_its_method_router_is_linked_too", || {
        let built = route_project();
        assert!(built.route_edges("src/main.rs").contains(&"GET /deep -> src/handlers/mod.rs:deep_line_handler".to_string()));
    }),
];
