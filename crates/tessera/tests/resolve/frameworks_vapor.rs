// codechi:test rit
//! The Vapor framework resolver (fork `src/resolution/frameworks/swift.ts`, `vaporResolver`), against `vapor-route-handlers.test.ts`,
//! `vapor-closure-routes.test.ts`, `vapor-closure-route-body.test.ts`, the Vapor part of `frameworks.test.ts` (the
//! extraction cases at 1918–2000 and the commented-route case at 2268–2284), and the Vapor-specific source branches
//! (detection, the handler claim, the pattern order). Extraction is read from `extract`; handler binding is read
//! through the driver, over the kernel's Swift nodes.
//!
//! The non-Swift extraction guard is tested directly: the same `use:` route text yields no nodes or references for a
//! non-`.swift` path and yields a route and reference for a `.swift` path.

use ::resolve_base::context::MemoryContext;
use ::resolve_base::context::ResolutionContext;
use ::resolve::frameworks::FrameworkExtractionResult;
use ::resolve::frameworks::FrameworkRegistry;
use ::resolve::frameworks::FrameworkResolver;
use ::resolve::rust::RustMemo;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

use crate::frameworks_support::{hand_node, reference, store_run, Project};

const PACKAGE: &str = "// swift-tools-version:5.9\nimport PackageDescription\nlet package = Package(name: \"App\", dependencies: [.package(url: \"https://github.com/vapor/vapor.git\", from: \"4.0.0\")])\n";

fn vapor() -> std::sync::Arc<dyn FrameworkResolver> {
    FrameworkRegistry::default()
        .get("vapor")
        .expect("the vapor resolver")
}

fn extract(content: &str) -> FrameworkExtractionResult {
    vapor().extract("routes.swift", content)
}

#[test]
fn a_vapor_extraction_of_a_non_swift_file_is_empty_while_the_same_text_as_swift_is_a_route() {
    // swift.ts 255–256: `extract` returns nothing for a file that does not end in `.swift`. The Swift name is the control.
    let text = "app.get(\"hello\", use: hello)\n";
    let other = vapor().extract("routes.ts", text);
    assert!(other.nodes.is_empty());
    assert!(other.references.is_empty());
    let swift = vapor().extract("routes.swift", text);
    assert_eq!(swift.nodes.len(), 1);
    assert!(!swift.references.is_empty());
}

#[test]
fn rit_a_vapor_route_written_through_the_store_reads_back_its_node_reference_and_edge() {
    // The store path as composed in `store_run`: the kernel's and the framework's batches are written, the handler
    // reference is pending before resolution, the route's one `references` edge is read back, and the reference is no
    // longer pending afterwards.
    let run = store_run(
        &[(
            "Sources/App/routes.swift",
            "import Vapor\nfunc routes(_ app: Application) throws {\n    app.get(\"hello\", use: hello)\n}\nfunc hello(req: Request) -> String { \"hi\" }\n",
        )],
        &[],
    );
    let route = run.nodes.iter().find(|n| n.kind == NodeKind::Route).expect("the stored route");
    // The fork's route node (swift.ts 296–325): id `route:{file}:{line}:{METHOD}:{path}`, name `METHOD path`, qualifiedName
    // `{file}::route:{path}`, language swift, columns 0 to `match[0].length` (`app.get("hello", use: hello` is 27 units).
    assert_eq!(route.id, "route:Sources/App/routes.swift:3:GET:/hello");
    assert_eq!(route.qualified_name, "Sources/App/routes.swift::route:/hello");
    assert_eq!(route.name, "GET /hello");
    assert_eq!(route.file_path, "Sources/App/routes.swift");
    assert_eq!(route.language, Language::Swift);
    assert_eq!((route.start_line, route.end_line), (3, 3));
    assert_eq!((route.start_column, route.end_column), (0, 27));
    let handler = run
        .nodes
        .iter()
        .find(|n| n.kind == NodeKind::Function && n.name == "hello")
        .expect("the stored handler");
    // The fork's `vaporHandlerRef` gives a bare `use: hello` the name `@hello` (swift.ts 463–471), of kind `references`.
    assert!(
        run.pending_before.iter().any(|r| {
            r.from_node_id == route.id
                && r.reference_name == "@hello"
                && r.reference_kind == ReferenceKind::Edge(EdgeKind::References)
                && r.line == 3
                && r.column == 0
                && r.file_path.as_deref() == Some("Sources/App/routes.swift")
                && r.language == Some(Language::Swift)
        }),
        "{:?}",
        run.pending_before
    );
    let edges: Vec<_> = run
        .edges
        .iter()
        .filter(|e| e.source == route.id && e.kind == EdgeKind::References)
        .collect();
    assert_eq!(edges.len(), 1, "{:?}", run.edges);
    assert_eq!(edges[0].target, handler.id);
    // The edge carries the reference's own coordinates (the `use:` handler on line 3, column 0), the resolver's name for
    // itself (`vapor`, at the fork's 0.9 for a handler), and the reference's spelling (`@hello`).
    assert_eq!((edges[0].line, edges[0].column), (Some(3), Some(0)));
    let meta = edges[0].metadata.as_ref().expect("the edge metadata");
    assert_eq!(meta.get("refName").and_then(|v| v.as_str()), Some("@hello"));
    assert_eq!(meta.get("framework").and_then(|v| v.as_str()), Some("vapor"));
    assert_eq!(meta.get("resolvedBy").and_then(|v| v.as_str()), Some("framework"));
    assert_eq!(meta.get("confidence").and_then(|v| v.as_f64()), Some(0.9));
    assert!(
        run.pending_after.iter().all(|r| r.from_node_id != route.id),
        "{:?}",
        run.pending_after
    );
}

fn names(nodes: &[Node]) -> Vec<String> {
    let mut names: Vec<String> = nodes.iter().map(|n| n.name.clone()).collect();
    names.sort();
    names
}

fn reference_names(result: &FrameworkExtractionResult) -> Vec<String> {
    let mut names: Vec<String> = result.references.iter().map(|r| r.reference_name.clone()).collect();
    names.sort();
    names
}

fn controller(name: &str, method: &str) -> String {
    format!(
        "import Vapor\nenum {name} {{\n    static func {method}(req: Request) async throws -> String {{ \"{name}\" }}\n}}\n"
    )
}

#[test]
fn an_app_get_with_use_is_a_route_whose_handler_is_named_by_its_at_form() {
    let found = extract("app.get(\"users\", use: listUsers)\n");
    assert_eq!(names(&found.nodes), ["GET /users"]);
    assert_eq!(found.references.len(), 1);
    assert_eq!(found.references[0].reference_name, "@listUsers");
    assert_eq!(found.references[0].reference_kind, ReferenceKind::Edge(EdgeKind::References));
    assert_eq!(found.references[0].line, 1);
}

#[test]
fn grouped_route_collection_routes_take_the_group_prefix_and_no_path_argument() {
    let found = extract(
        "func boot(routes: RoutesBuilder) throws {\n    let todos = routes.grouped(\"todos\")\n    todos.get(use: index)\n    todos.post(use: create)\n    todos.group(\":todoID\") { todo in\n        todo.delete(use: delete)\n    }\n}\n",
    );
    assert_eq!(names(&found.nodes), ["DELETE /todos/:todoID", "GET /todos", "POST /todos"]);
    assert_eq!(reference_names(&found), ["@create", "@delete", "@index"]);
}

#[test]
fn a_use_self_handler_and_non_string_path_segments_keep_only_the_strings() {
    let found = extract("router.get(\"users\", User.parameter, \"edit\", use: self.editUserHandler)\n");
    assert_eq!(names(&found.nodes), ["GET /users/edit"]);
    assert_eq!(found.references[0].reference_name, "@editUserHandler");
}

#[test]
fn a_get_call_without_use_is_no_route() {
    let found = extract("let host = Environment.get(\"DATABASE_HOST\") ?? \"localhost\"\n");
    assert!(found.nodes.is_empty());
}

#[test]
fn a_long_argument_list_without_use_is_no_route() {
    // Sixty labelled arguments and no `use:`: route matching reads the whole list and finds no handler, so no route.
    let args = (0..60).map(|i| format!("arg{i}: value{i}")).collect::<Vec<_>>().join(", ");
    let source = format!("app.get({args})\n");
    let found = extract(&source);
    assert!(found.nodes.is_empty());
}

#[test]
fn every_vapor_route_shape_is_read_after_the_argument_rewrite() {
    let found = extract(
        "admin.get(use: self.list)\napp.get(\"users\", use: listUsers)\nrouter.post(\"users\", User.parameter, \"edit\", use: UserController.edit)\napp.patch(\":id\" ,  \"meta\" ,  use: update)\napp.get(\n  \"multi\",\n  \"line\",\n  use: multiLine\n)\n",
    );
    let mut names_in_order: Vec<String> = found.nodes.iter().map(|n| n.name.clone()).collect();
    names_in_order.sort();
    assert_eq!(names_in_order, ["GET /", "GET /multi/line", "GET /users", "PATCH /:id/meta", "POST /users/edit"]);
    let refs: Vec<&str> = found.references.iter().map(|r| r.reference_name.as_str()).collect();
    assert_eq!(refs, ["@list", "@listUsers", "UserController@edit", "@update", "@multiLine"]);
}

#[test]
fn a_commented_app_method_call_is_no_route() {
    let found = extract("\n// app.get(\"fake\", use: fakeHandler)\n/* app.post(\"also-fake\", use: anotherHandler) */\napp.get(\"real\", use: listUsers)\n");
    assert_eq!(names(&found.nodes), ["GET /real"]);
    assert_eq!(reference_names(&found), ["@listUsers"]);
}

#[test]
fn a_route_end_column_counts_utf16_units_of_the_matched_text() {
    // `app.get("🙂", use: hello` is 24 UTF-16 units: the emoji is a surrogate pair.
    let found = extract("app.get(\"🙂\", use: hello)\n");
    assert_eq!(found.nodes[0].start_column, 0);
    assert_eq!(found.nodes[0].end_column, 24);
}

#[test]
fn closure_routes_for_http_websocket_and_grouped_on_are_routes_and_an_if_let_or_client_call_is_not() {
    let found = extract(
        "func routes(_ app: Application) throws {\n    app.get(\"hello\", \":name\") { req async throws -> String in\n        guard let name = req.parameters.get(\"name\") else { throw Abort(.badRequest) }\n        return \"Hello, \\(name)\"\n    }\n    app.webSocket(\"chat\") { req, client in\n        client.send(\"hi\")\n    }\n    let todos = app.grouped(\"todos\")\n    todos.on(.POST, \"import\", body: .collect(maxSize: \"1mb\"), use: importTodos)\n}\n\nfunc lookup(req: Request) async throws -> String {\n    if let owner = req.parameters.get(\"owner\") {\n        return owner\n    }\n    let res = try await req.client.get(\"https://example.com\") { out in\n        try out.query.encode([\"q\": \"x\"])\n    }\n    return \"\\(res.status)\"\n}\n",
    );
    assert_eq!(names(&found.nodes), ["GET /hello/:name", "POST /todos/import", "WS /chat"]);
}

#[test]
fn a_closure_route_body_gives_the_route_its_calls_with_the_receiver_kept() {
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
}

#[test]
fn a_vapor_handler_reference_is_claimed_only_in_its_at_form() {
    let vapor = vapor();
    assert!(vapor.claims_reference("SearchController@show"));
    assert!(vapor.claims_reference("@index"));
    assert!(!vapor.claims_reference("show"));
    assert!(!vapor.claims_reference("Search@"));
}

#[test]
fn vapor_is_detected_by_a_package_manifest_that_names_it() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("Package.swift", PACKAGE);
    assert_eq!(vapor().detect(&ctx), Ok(true));
}

#[test]
fn vapor_is_detected_by_a_swift_file_that_imports_it() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("Sources/App/routes.swift", "import Vapor\n");
    assert_eq!(vapor().detect(&ctx), Ok(true));
}

#[test]
fn vapor_is_not_detected_by_a_project_that_names_neither() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("Sources/App/main.swift", "import Foundation\n");
    assert_eq!(vapor().detect(&ctx), Ok(false));
}

fn vapor_answer(name: &str, ctx: &MemoryContext) -> Option<(String, f64)> {
    let r = reference("fn:caller", name, ReferenceKind::Edge(EdgeKind::References), Language::Swift, "Sources/App/routes.swift", 1);
    let found = vapor().resolve(&r, ctx, &RustMemo::default())?;
    let node = ctx.get_node_by_id(&found.target_node_id)?;
    Some((format!("{}:{}", node.file_path, node.qualified_name), found.confidence))
}

fn swift(kind: NodeKind, name: &str, file: &str) -> Node {
    hand_node(kind, name, name, file, Language::Swift, 1)
}

#[test]
fn a_controller_suffix_resolves_a_class_in_a_controllers_folder_at_point_eight_five() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("Sources/App/Controllers/SearchController.swift", "");
    ctx.add_node(swift(NodeKind::Class, "SearchController", "Sources/App/Controllers/SearchController.swift"));
    assert_eq!(
        vapor_answer("SearchController", &ctx),
        Some(("Sources/App/Controllers/SearchController.swift:SearchController".into(), 0.85))
    );
}

#[test]
fn a_plain_name_resolves_a_class_in_a_models_folder_at_point_seven_five() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("Sources/App/Models/Todo.swift", "");
    ctx.add_node(swift(NodeKind::Class, "Todo", "Sources/App/Models/Todo.swift"));
    assert_eq!(
        vapor_answer("Todo", &ctx),
        Some(("Sources/App/Models/Todo.swift:Todo".into(), 0.75))
    );
}

#[test]
fn a_middleware_name_is_answered_by_the_model_pattern_first_so_its_own_pattern_is_never_reached() {
    // The model pattern (0.75, any class of the name) comes before the middleware pattern (0.8) in the resolver: a
    // PascalCase `AuthMiddleware` is a model answer.
    let mut ctx = MemoryContext::default();
    ctx.add_file("Sources/App/Middleware/AuthMiddleware.swift", "");
    ctx.add_node(swift(NodeKind::Class, "AuthMiddleware", "Sources/App/Middleware/AuthMiddleware.swift"));
    assert_eq!(
        vapor_answer("AuthMiddleware", &ctx),
        Some(("Sources/App/Middleware/AuthMiddleware.swift:AuthMiddleware".into(), 0.75))
    );
}

#[test]
fn the_vapor_resolver_answers_only_swift_references() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("Sources/App/Controllers/SearchController.swift", "");
    ctx.add_node(swift(NodeKind::Class, "SearchController", "Sources/App/Controllers/SearchController.swift"));
    let r = reference("fn:caller", "SearchController", ReferenceKind::Edge(EdgeKind::References), Language::Objc, "Sources/App/routes.m", 1);
    assert!(vapor().resolve(&r, &ctx, &RustMemo::default()).is_none());
}

#[test]
fn a_handler_binds_to_the_type_it_names_including_nested_types_and_extensions() {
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
}

#[test]
fn a_handler_binds_to_the_overload_that_takes_the_request_wherever_it_sits() {
    let built = Project::new()
        .disk("Package.swift", PACKAGE)
        .src("Sources/App/routes.swift", "import Vapor\nfunc routes(_ app: Application) throws {\n    app.get(\"sitemap\", use: SiteMapController.index)\n}\n")
        .src(
            "Sources/App/Controllers/SiteMapController.swift",
            "import Vapor\nenum SiteMapController {\n    static func index(packages: [String]) -> String { packages.joined() }\n    @Sendable\n    static func index(req: Request) async throws -> String { index(packages: []) }\n}\n",
        )
        .build();
    let handlers = built.route_handlers("GET /sitemap");
    let lines: Vec<(String, String, u32)> = handlers
        .iter()
        .map(|n| (n.file_path.clone(), n.qualified_name.clone(), n.start_line))
        .collect();
    assert_eq!(
        lines,
        [(
            "Sources/App/Controllers/SiteMapController.swift".to_string(),
            "SiteMapController::index".to_string(),
            4,
        )]
    );
}

#[test]
fn a_bare_or_self_handler_binds_to_the_type_the_route_is_written_in() {
    let built = Project::new()
        .disk("Package.swift", PACKAGE)
        .src(
            "Sources/App/Controllers/Collections.swift",
            "import Vapor\nstruct TodoController: RouteCollection {\n    func boot(routes: RoutesBuilder) throws {\n        let todos = routes.grouped(\"todos\")\n        todos.get(use: index)\n        todos.post(use: self.create)\n    }\n    func index(req: Request) async throws -> String { \"todos\" }\n    func create(req: Request) async throws -> String { \"new todo\" }\n}\nstruct UserController: RouteCollection {\n    func boot(routes: RoutesBuilder) throws {\n        let users = routes.grouped(\"users\")\n        users.get(use: index)\n    }\n    func index(req: Request) async throws -> String { \"users\" }\n}\n",
        )
        .src(
            "Sources/App/Controllers/Tags.swift",
            "import Vapor\nstruct TagController: RouteCollection {\n    func boot(routes: RoutesBuilder) throws {\n        routes.get(\"tags\", use: self.index)\n    }\n}\n",
        )
        .src(
            "Sources/App/Controllers/Tags+handlers.swift",
            "import Vapor\nextension TagController {\n    func index(req: Request) async throws -> String { \"tags\" }\n}\n",
        )
        .src(
            "Sources/App/routes.swift",
            "import Vapor\nfunc routes(_ app: Application) throws {\n    let todos = TodoController()\n    app.get(\"all-todos\", use: todos.index)\n    app.get(\"hello\", use: hello)\n}\nfunc hello(req: Request) -> String { \"hi\" }\n",
        )
        .build();
    assert_eq!(
        built.route_lines(),
        [
            "GET /all-todos :4 -> Sources/App/Controllers/Collections.swift:TodoController::index",
            "GET /hello :5 -> Sources/App/routes.swift:hello",
            "GET /tags :4 -> Sources/App/Controllers/Tags+handlers.swift:TagController::index",
            "GET /todos :5 -> Sources/App/Controllers/Collections.swift:TodoController::index",
            "GET /users :14 -> Sources/App/Controllers/Collections.swift:UserController::index",
            "POST /todos :6 -> Sources/App/Controllers/Collections.swift:TodoController::create",
        ]
    );
}

#[test]
fn a_closure_route_is_linked_to_the_method_its_body_calls_through_the_driver() {
    let built = Project::new()
        .disk("Package.swift", PACKAGE)
        .src(
            "Sources/App/Greeter.swift",
            "import Vapor\nenum Greeter {\n    static func greeting(for name: String) -> String { \"hi \\(name)\" }\n    static func audit(_ name: String) {}\n}\n",
        )
        .src(
            "Sources/App/routes.swift",
            "import Vapor\nfunc routes(_ app: Application) throws {\n    app.get(\"hello\", \":name\") { req async throws -> String in\n        let name = req.parameters.get(\"name\") ?? \"world\"\n        Greeter.audit(name)\n        return Greeter.greeting(for: name)\n    }\n}\n",
        )
        .build();
    let callees = built.targets("GET /hello/:name", EdgeKind::Calls);
    assert_eq!(callees, ["Sources/App/Greeter.swift:Greeter::audit", "Sources/App/Greeter.swift:Greeter::greeting"]);
}

/// The calls the closure route named `route` makes, in reference order.
fn closure_calls(found: &FrameworkExtractionResult, route: &str) -> Vec<String> {
    let id = found.nodes.iter().find(|n| n.name == route).expect("the route").id.clone();
    found
        .references
        .iter()
        .filter(|r| r.from_node_id == id && r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls))
        .map(|r| r.reference_name.clone())
        .collect()
}

#[test]
fn a_closure_body_skips_braces_and_parentheses_inside_string_literals_and_escaped_quotes() {
    // `closingBrace` skips string literals, and a backslash skips the quote it escapes, so the body ends at its own `}`
    // and each call after the strings is read (swift.ts 404–417).
    let found = extract(
        r#"import Vapor
func routes(_ app: Application) throws {
    app.get("hello", ":name") { req async throws -> String in
        let brace = "} { ) ("
        let quoted = "say \"}\" now"
        Greeter.audit(brace)
        return Greeter.greeting(for: quoted)
    }
}
"#,
    );
    assert_eq!(names(&found.nodes), ["GET /hello/:name"]);
    assert_eq!(closure_calls(&found, "GET /hello/:name"), ["Greeter.audit", "Greeter.greeting"]);
}

#[test]
fn a_closure_route_with_no_closing_brace_is_a_route_with_no_calls() {
    // closing_brace returns None for an unbalanced body, so extraction keeps the route without reading body calls.
    let found = extract("app.get(\"open\", \":name\") { req async throws -> String in\n    Greeter.audit(req)\n");
    assert_eq!(names(&found.nodes), ["GET /open/:name"]);
    assert!(found.references.is_empty());
}

#[test]
fn a_call_repeated_in_a_closure_body_is_named_once() {
    // `closureCallNames` keeps the first of each name (swift.ts 436).
    let found = extract("app.get(\"twice\") { req in\n    Greeter.audit(req)\n    Greeter.audit(req)\n}\n");
    assert_eq!(closure_calls(&found, "GET /twice"), ["Greeter.audit"]);
}

#[test]
fn a_keyword_before_a_parenthesis_in_a_closure_body_is_no_call() {
    // `if (…)` and `guard (…)` are Swift keywords, not calls (SWIFT_NOT_CALLS, swift.ts 419, applied at 434).
    let found = extract(
        "app.get(\"guarded\") { req in\n    if (req.isAuthorized) { Greeter.audit(req) }\n    guard (req.id) else { return }\n    return Greeter.greeting(for: \"x\")\n}\n",
    );
    assert_eq!(closure_calls(&found, "GET /guarded"), ["Greeter.audit", "Greeter.greeting"]);
}

#[test]
fn a_call_keeps_its_receiver_and_a_call_on_a_call_result_is_not_named() {
    // `req.auth.require(` keeps its receiver chain. In `Greeter.audit(req).finish(req)` the `finish` follows a call's
    // `)`: a member of an expression names nothing, so only `Greeter.audit` is read (swift.ts 433–434).
    let found = extract("app.get(\"chain\") { req in\n    req.auth.require(User.self)\n    Greeter.audit(req).finish(req)\n}\n");
    assert_eq!(closure_calls(&found, "GET /chain"), ["req.auth.require", "Greeter.audit"]);
}
