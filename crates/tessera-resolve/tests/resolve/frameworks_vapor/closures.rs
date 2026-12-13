use super::*;

pub(crate) const CASES: &[crate::Case] = &[
    ("a_handler_binds_to_the_overload_that_takes_the_request_wherever_it_sits", || {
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
    }),
    ("a_bare_or_self_handler_binds_to_the_type_the_route_is_written_in", || {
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
    }),
    ("a_closure_route_is_linked_to_the_method_its_body_calls_through_the_driver", || {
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
    }),
    ("a_closure_body_skips_braces_and_parentheses_inside_string_literals_and_escaped_quotes", || {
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
    }),
    ("a_closure_route_with_no_closing_brace_is_a_route_with_no_calls", || {
        // closing_brace returns None for an unbalanced body, so extraction keeps the route without reading body calls.
        let found = extract("app.get(\"open\", \":name\") { req async throws -> String in\n    Greeter.audit(req)\n");
        assert_eq!(names(&found.nodes), ["GET /open/:name"]);
        assert!(found.references.is_empty());
    }),
    ("a_call_repeated_in_a_closure_body_is_named_once", || {
        // `closureCallNames` keeps the first of each name (swift.ts 436).
        let found = extract("app.get(\"twice\") { req in\n    Greeter.audit(req)\n    Greeter.audit(req)\n}\n");
        assert_eq!(closure_calls(&found, "GET /twice"), ["Greeter.audit"]);
    }),
    ("a_keyword_before_a_parenthesis_in_a_closure_body_is_no_call", || {
        // `if (…)` and `guard (…)` are Swift keywords, not calls (SWIFT_NOT_CALLS, swift.ts 419, applied at 434).
        let found = extract(
            "app.get(\"guarded\") { req in\n    if (req.isAuthorized) { Greeter.audit(req) }\n    guard (req.id) else { return }\n    return Greeter.greeting(for: \"x\")\n}\n",
        );
        assert_eq!(closure_calls(&found, "GET /guarded"), ["Greeter.audit", "Greeter.greeting"]);
    }),
    ("a_call_keeps_its_receiver_and_a_call_on_a_call_result_is_not_named", || {
        // `req.auth.require(` keeps its receiver chain. In `Greeter.audit(req).finish(req)` the `finish` follows a call's
        // `)`: a member of an expression names nothing, so only `Greeter.audit` is read (swift.ts 433–434).
        let found = extract("app.get(\"chain\") { req in\n    req.auth.require(User.self)\n    Greeter.audit(req).finish(req)\n}\n");
        assert_eq!(closure_calls(&found, "GET /chain"), ["req.auth.require", "Greeter.audit"]);
    }),
];
