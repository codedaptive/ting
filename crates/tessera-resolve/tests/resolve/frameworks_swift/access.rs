use super::*;

pub(crate) const CASES: &[crate::Case] = &[
    ("a_swift_view_declared_inside_a_function_is_no_answer_outside_it_and_answers_inside_it", || {
        // Fork lexical reach (is_lexically_reachable, lexical_scope_of): a type a function body declares is named only from
        // inside that body. The struct is qualified under the real `build` node, so its scope is the body's lines. The
        // outside reference is in another file. The inside reference is written directly on line 3, because `answer` fixes
        // line 1, and the framework is asked for it directly.
        let ctx = indexed(&[
            ("App/Build.swift", LOCAL_VIEW),
            ("App/Other.swift", "func other() { HomeView() }\n"),
        ]);
        let local = ctx.get_nodes_by_name("HomeView").into_iter().next().expect("the local view");
        assert_eq!(local.qualified_name, "build::HomeView");
        let build = ctx.get_nodes_by_name("build").into_iter().next().expect("the enclosing function");
        assert!(build.start_line <= local.start_line && local.end_line <= build.end_line);
        let outside = reference(
            "fn:App/Other.swift:other:1",
            "HomeView",
            ReferenceKind::Edge(EdgeKind::References),
            Language::Swift,
            "App/Other.swift",
            1,
        );
        assert!(framework("swiftui").resolve(&outside, &ctx, &RustMemo::default()).is_none());
        let inside = reference(
            &build.id,
            "HomeView",
            ReferenceKind::Edge(EdgeKind::References),
            Language::Swift,
            "App/Build.swift",
            3,
        );
        let found = framework("swiftui")
            .resolve(&inside, &ctx, &RustMemo::default())
            .expect("the local view, from inside its function");
        assert_eq!(found.target_node_id, local.id);
        assert_eq!(found.confidence, 0.85);
        assert_eq!(found.resolved_by, ResolvedBy::Framework);
    }),
    ("a_private_swift_struct_is_no_answer_across_files_and_answers_in_its_own_file", || {
        // Fork file-local privacy (private_is_file_local): a private Swift type is named from its own file only. The same
        // struct without `private` is answered across files, so the cross-file None is the privacy rule and no other
        // disqualifier.
        let private = indexed(&[("App/Models/Account.swift", PRIVATE_MODEL)]);
        let declared = private.get_nodes_by_name("Account").into_iter().next().expect("the struct");
        assert!(declared.visibility == Some(Visibility::Private));
        assert_eq!(answer("swiftui", "Account", "App/Other/Root.swift", Language::Swift, &private), None);
        assert_eq!(
            answer("swiftui", "Account", "App/Models/Account.swift", Language::Swift, &private),
            Some(("App/Models/Account.swift:Account".into(), 0.7))
        );
        let open = indexed(&[("App/Models/Account.swift", OPEN_MODEL)]);
        assert_eq!(
            answer("swiftui", "Account", "App/Other/Root.swift", Language::Swift, &open),
            Some(("App/Models/Account.swift:Account".into(), 0.7))
        );
    }),
    ("a_view_in_the_conventional_screens_folder_wins_over_an_earlier_copy_in_another_folder", || {
        // Two structs named `HomeView`, neither beside the caller, the first listed in a folder no convention names. SwiftUI's
        // view convention prefers /Screens/ (pick_by_name_and_kind), so the second copy wins although it is listed second.
        // The sole-candidate control proves the nonconventional copy is eligible, so the two-candidate win is preference.
        let both = indexed(&[
            ("App/Other/HomeView.swift", "struct HomeView {}\n"),
            ("App/Screens/HomeView.swift", "struct HomeView {}\n"),
        ]);
        assert_eq!(
            answer("swiftui", "HomeView", "App/Root/Root.swift", Language::Swift, &both),
            Some(("App/Screens/HomeView.swift:HomeView".into(), 0.85))
        );
        let sole = indexed(&[("App/Other/HomeView.swift", "struct HomeView {}\n")]);
        assert_eq!(
            answer("swiftui", "HomeView", "App/Root/Root.swift", Language::Swift, &sole),
            Some(("App/Other/HomeView.swift:HomeView".into(), 0.85))
        );
    }),
];
