use super::*;

pub(crate) const CASES: &[crate::Case] = &[
    ("closure_routes_for_http_websocket_and_grouped_on_are_routes_and_an_if_let_or_client_call_is_not", || {
        let found = extract(
            "func routes(_ app: Application) throws {\n    app.get(\"hello\", \":name\") { req async throws -> String in\n        guard let name = req.parameters.get(\"name\") else { throw Abort(.badRequest) }\n        return \"Hello, \\(name)\"\n    }\n    app.webSocket(\"chat\") { req, client in\n        client.send(\"hi\")\n    }\n    let todos = app.grouped(\"todos\")\n    todos.on(.POST, \"import\", body: .collect(maxSize: \"1mb\"), use: importTodos)\n}\n\nfunc lookup(req: Request) async throws -> String {\n    if let owner = req.parameters.get(\"owner\") {\n        return owner\n    }\n    let res = try await req.client.get(\"https://example.com\") { out in\n        try out.query.encode([\"q\": \"x\"])\n    }\n    return \"\\(res.status)\"\n}\n",
        );
        assert_eq!(names(&found.nodes), ["GET /hello/:name", "POST /todos/import", "WS /chat"]);
    }),
    ("a_closure_route_body_gives_the_route_its_calls_with_the_receiver_kept", || {
        let found = extract(
            "import Vapor\n\nfunc routes(_ app: Application) throws {\n    app.get(\"hello\", \":name\") { req async throws -> String in\n        let name = req.parameters.get(\"name\") ?? \"world\"\n        Greeter.audit(name)\n        return Greeter.greeting(for: name)\n    }\n}\n",
        );
        let route = found.nodes.iter().find(|n| n.name == "GET /hello/:name").expect("the closure route");
        let calls: Vec<&str> = found
            .references
            .iter()
            .filter(|r| r.from_node_id == route.id && r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls))
            .map(|r| r.reference_name.as_str())
            .collect();
        assert_eq!(calls, ["req.parameters.get", "Greeter.audit", "Greeter.greeting"]);
    }),
    ("a_vapor_handler_reference_is_claimed_only_in_its_at_form", || {
        let vapor = vapor();
        assert!(vapor.claims_reference("SearchController@show"));
        assert!(vapor.claims_reference("@index"));
        assert!(!vapor.claims_reference("show"));
        assert!(!vapor.claims_reference("Search@"));
    }),
    ("vapor_is_detected_by_a_package_manifest_that_names_it", || {
        let mut ctx = MemoryContext::default();
        ctx.add_disk_file("Package.swift", PACKAGE);
        assert_eq!(vapor().detect(&ctx), Ok(true));
    }),
    ("vapor_is_detected_by_a_swift_file_that_imports_it", || {
        let mut ctx = MemoryContext::default();
        ctx.add_file("Sources/App/routes.swift", "import Vapor\n");
        assert_eq!(vapor().detect(&ctx), Ok(true));
    }),
    ("vapor_is_not_detected_by_a_project_that_names_neither", || {
        let mut ctx = MemoryContext::default();
        ctx.add_file("Sources/App/main.swift", "import Foundation\n");
        assert_eq!(vapor().detect(&ctx), Ok(false));
    }),
    ("a_controller_suffix_resolves_a_class_in_a_controllers_folder_at_point_eight_five", || {
        let mut ctx = MemoryContext::default();
        ctx.add_file("Sources/App/Controllers/SearchController.swift", "");
        ctx.add_node(swift(NodeKind::Class, "SearchController", "Sources/App/Controllers/SearchController.swift"));
        assert_eq!(
            vapor_answer("SearchController", &ctx),
            Some(("Sources/App/Controllers/SearchController.swift:SearchController".into(), 0.85))
        );
    }),
    ("a_plain_name_resolves_a_class_in_a_models_folder_at_point_seven_five", || {
        let mut ctx = MemoryContext::default();
        ctx.add_file("Sources/App/Models/Todo.swift", "");
        ctx.add_node(swift(NodeKind::Class, "Todo", "Sources/App/Models/Todo.swift"));
        assert_eq!(
            vapor_answer("Todo", &ctx),
            Some(("Sources/App/Models/Todo.swift:Todo".into(), 0.75))
        );
    }),
    ("a_middleware_name_is_answered_by_the_model_pattern_first_so_its_own_pattern_is_never_reached", || {
        // The model pattern (0.75, any class of the name) comes before the middleware pattern (0.8) in the resolver: a
        // PascalCase `AuthMiddleware` is a model answer.
        let mut ctx = MemoryContext::default();
        ctx.add_file("Sources/App/Middleware/AuthMiddleware.swift", "");
        ctx.add_node(swift(NodeKind::Class, "AuthMiddleware", "Sources/App/Middleware/AuthMiddleware.swift"));
        assert_eq!(
            vapor_answer("AuthMiddleware", &ctx),
            Some(("Sources/App/Middleware/AuthMiddleware.swift:AuthMiddleware".into(), 0.75))
        );
    }),
    ("the_vapor_resolver_answers_only_swift_references", || {
        let mut ctx = MemoryContext::default();
        ctx.add_file("Sources/App/Controllers/SearchController.swift", "");
        ctx.add_node(swift(NodeKind::Class, "SearchController", "Sources/App/Controllers/SearchController.swift"));
        let r = reference("fn:caller", "SearchController", ReferenceKind::Edge(EdgeKind::References), Language::Objc, "Sources/App/routes.m", 1);
        assert!(vapor().resolve(&r, &ctx, &RustMemo::default()).is_none());
    }),
    ("a_handler_binds_to_the_type_it_names_including_nested_types_and_extensions", || {
        let built = Project::new()
            .disk("Package.swift", PACKAGE)
            .src(
                "Sources/App/routes.swift",
                "import Vapor\nfunc routes(_ app: Application) throws {\n    app.get(\"authors\", use: AuthorController.show)\n    app.get(\"search\", use: SearchController.show)\n    app.get(\"health\", use: HealthCheckController.show)\n    app.get(\"packages\", use: PackageController.show)\n    app.get(\"api\", \"packages\", use: API.PackageController.get)\n    app.get(\"api\", \"search\", use: API.SearchController.get)\n    app.get(\"missing\", use: MissingController.show)\n}\n",
            )
            .src("Sources/App/Controllers/AuthorController.swift", &controller("AuthorController", "show"))
            .src("Sources/App/Controllers/SearchController.swift", &controller("SearchController", "show"))
            .src("Sources/App/Controllers/HealthCheckController.swift", &controller("HealthCheckController", "show"))
            .src("Sources/App/Controllers/PackageController.swift", "import Vapor\nenum PackageController {}\n")
            .src(
                "Sources/App/Controllers/PackageController+routes.swift",
                "import Vapor\nextension PackageController {\n    static func show(req: Request) async throws -> String { \"package\" }\n    static func get(req: Request) async throws -> String { \"html get\" }\n}\n",
            )
            .src("Sources/App/Controllers/API/API.swift", "enum API {}\n")
            .src(
                "Sources/App/Controllers/API/API+PackageController.swift",
                "import Vapor\nextension API {\n    enum PackageController {\n        static func get(req: Request) async throws -> String { \"api package\" }\n    }\n}\n",
            )
            .src(
                "Sources/App/Controllers/API/API+SearchController.swift",
                "import Vapor\nextension API {\n    enum SearchController {}\n}\nextension API.SearchController {\n    static func get(req: Request) async throws -> String { \"api search\" }\n}\n",
            )
            .build();
        assert_eq!(
            built.route_lines(),
            [
                "GET /api/packages :7 -> Sources/App/Controllers/API/API+PackageController.swift:API::PackageController::get",
                "GET /api/search :8 -> Sources/App/Controllers/API/API+SearchController.swift:SearchController::get",
                "GET /authors :3 -> Sources/App/Controllers/AuthorController.swift:AuthorController::show",
                "GET /health :5 -> Sources/App/Controllers/HealthCheckController.swift:HealthCheckController::show",
                "GET /missing :9 -> nothing",
                "GET /packages :6 -> Sources/App/Controllers/PackageController+routes.swift:PackageController::show",
                "GET /search :4 -> Sources/App/Controllers/SearchController.swift:SearchController::show",
            ]
        );
    }),
];
