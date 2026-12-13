use super::*;

pub(crate) const CASES: &[crate::Case] = &[
    ("a_vapor_extraction_of_a_non_swift_file_is_empty_while_the_same_text_as_swift_is_a_route", || {
        // swift.ts 255–256: `extract` returns nothing for a file that does not end in `.swift`. The Swift name is the control.
        let text = "app.get(\"hello\", use: hello)\n";
        let other = vapor().extract("routes.ts", text);
        assert!(other.nodes.is_empty());
        assert!(other.references.is_empty());
        let swift = vapor().extract("routes.swift", text);
        assert_eq!(swift.nodes.len(), 1);
        assert!(!swift.references.is_empty());
    }),
    ("rit_a_vapor_route_written_through_the_store_reads_back_its_node_reference_and_edge", || {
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
    }),
    ("an_app_get_with_use_is_a_route_whose_handler_is_named_by_its_at_form", || {
        let found = extract("app.get(\"users\", use: listUsers)\n");
        assert_eq!(names(&found.nodes), ["GET /users"]);
        assert_eq!(found.references.len(), 1);
        assert_eq!(found.references[0].reference_name, "@listUsers");
        assert_eq!(found.references[0].reference_kind, ReferenceKind::Edge(EdgeKind::References));
        assert_eq!(found.references[0].line, 1);
    }),
    ("grouped_route_collection_routes_take_the_group_prefix_and_no_path_argument", || {
        let found = extract(
            "func boot(routes: RoutesBuilder) throws {\n    let todos = routes.grouped(\"todos\")\n    todos.get(use: index)\n    todos.post(use: create)\n    todos.group(\":todoID\") { todo in\n        todo.delete(use: delete)\n    }\n}\n",
        );
        assert_eq!(names(&found.nodes), ["DELETE /todos/:todoID", "GET /todos", "POST /todos"]);
        assert_eq!(reference_names(&found), ["@create", "@delete", "@index"]);
    }),
    ("a_use_self_handler_and_non_string_path_segments_keep_only_the_strings", || {
        let found = extract("router.get(\"users\", User.parameter, \"edit\", use: self.editUserHandler)\n");
        assert_eq!(names(&found.nodes), ["GET /users/edit"]);
        assert_eq!(found.references[0].reference_name, "@editUserHandler");
    }),
    ("a_get_call_without_use_is_no_route", || {
        let found = extract("let host = Environment.get(\"DATABASE_HOST\") ?? \"localhost\"\n");
        assert!(found.nodes.is_empty());
    }),
    ("a_long_argument_list_without_use_is_no_route", || {
        // Sixty labelled arguments and no `use:`: route matching reads the whole list and finds no handler, so no route.
        let args = (0..60).map(|i| format!("arg{i}: value{i}")).collect::<Vec<_>>().join(", ");
        let source = format!("app.get({args})\n");
        let found = extract(&source);
        assert!(found.nodes.is_empty());
    }),
    ("every_vapor_route_shape_is_read_after_the_argument_rewrite", || {
        let found = extract(
            "admin.get(use: self.list)\napp.get(\"users\", use: listUsers)\nrouter.post(\"users\", User.parameter, \"edit\", use: UserController.edit)\napp.patch(\":id\" ,  \"meta\" ,  use: update)\napp.get(\n  \"multi\",\n  \"line\",\n  use: multiLine\n)\n",
        );
        let mut names_in_order: Vec<String> = found.nodes.iter().map(|n| n.name.clone()).collect();
        names_in_order.sort();
        assert_eq!(names_in_order, ["GET /", "GET /multi/line", "GET /users", "PATCH /:id/meta", "POST /users/edit"]);
        let refs: Vec<&str> = found.references.iter().map(|r| r.reference_name.as_str()).collect();
        assert_eq!(refs, ["@list", "@listUsers", "UserController@edit", "@update", "@multiLine"]);
    }),
    ("a_commented_app_method_call_is_no_route", || {
        let found = extract("\n// app.get(\"fake\", use: fakeHandler)\n/* app.post(\"also-fake\", use: anotherHandler) */\napp.get(\"real\", use: listUsers)\n");
        assert_eq!(names(&found.nodes), ["GET /real"]);
        assert_eq!(reference_names(&found), ["@listUsers"]);
    }),
    ("a_route_end_column_counts_utf16_units_of_the_matched_text", || {
        // `app.get("🙂", use: hello` is 24 UTF-16 units: the emoji is a surrogate pair.
        let found = extract("app.get(\"🙂\", use: hello)\n");
        assert_eq!(found.nodes[0].start_column, 0);
        assert_eq!(found.nodes[0].end_column, 24);
    }),
];
