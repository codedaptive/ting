use super::*;

pub(crate) const CASES: &[crate::Case] = &[
    ("swiftui_and_uikit_extract_no_nodes_and_no_references", || {
        let source = "import SwiftUI\nstruct HomeView: View {\n    var body: some View { Text(\"Home\") }\n}\n";
        for name in ["swiftui", "uikit"] {
            let found = framework(name).extract("App/HomeView.swift", source);
            assert!(found.nodes.is_empty(), "{name} extracts nodes");
            assert!(found.references.is_empty(), "{name} extracts references");
        }
    }),
    ("a_swiftui_view_is_indexed_once_as_its_struct", || {
        let built = Project::new()
            .src(
                "App/HomeView.swift",
                "import SwiftUI\nstruct HomeView: View {\n    var body: some View { Text(\"Home\") }\n}\n\n#Preview {\n    HomeView()\n}\n",
            )
            .src(
                "App/App.swift",
                "import SwiftUI\n@main\nstruct HomeApp: App {\n    var body: some Scene { WindowGroup { HomeView() } }\n}\n",
            )
            .build();
        let view: Vec<NodeKind> = built.named("HomeView").iter().map(|n| n.kind).collect();
        let app: Vec<NodeKind> = built.named("HomeApp").iter().map(|n| n.kind).collect();
        assert_eq!(view, [NodeKind::Struct]);
        assert_eq!(app, [NodeKind::Struct]);
    }),
    ("a_manager_suffix_resolves_a_class_in_a_managers_folder_at_point_eight_five", || {
        let ctx = ctx(
            &[("App/Managers/SessionManager.swift", "class SessionManager {}\n")],
            vec![swift_node(NodeKind::Class, "SessionManager", "App/Managers/SessionManager.swift")],
        );
        assert_eq!(
            swiftui_answer("SessionManager", "App/Other/Root.swift", &ctx),
            Some(("App/Managers/SessionManager.swift:SessionManager".into(), 0.85))
        );
    }),
    ("a_protocol_named_like_a_view_is_no_swiftui_answer", || {
        // The view pattern takes a struct, and the model pattern takes a struct or a class: a protocol is neither.
        let ctx = ctx(
            &[("App/Views/HomeView.swift", "protocol HomeView {}\n")],
            vec![swift_node(NodeKind::Protocol, "HomeView", "App/Views/HomeView.swift")],
        );
        assert_eq!(swiftui_answer("HomeView", "App/Other/Root.swift", &ctx), None);
    }),
    ("a_plain_pascal_name_outside_every_preferred_folder_is_still_answered_at_point_seven", || {
        // The model folders are a preference: with no candidate in one, the first candidate of the kind is the answer.
        let ctx = ctx(
            &[("App/Lib/Account.swift", "struct Account {}\n")],
            vec![swift_node(NodeKind::Struct, "Account", "App/Lib/Account.swift")],
        );
        assert_eq!(
            swiftui_answer("Account", "App/Other/Root.swift", &ctx),
            Some(("App/Lib/Account.swift:Account".into(), 0.7))
        );
    }),
    ("two_candidates_of_equal_rank_give_the_first_one_the_context_lists", || {
        // Both are structs in a Models folder: the same pattern, folder and rank, so discovery order decides.
        let ctx = ctx(
            &[("App/Models/Team/Roster.swift", ""), ("App/Models/Club/Roster.swift", "")],
            vec![
                swift_node(NodeKind::Struct, "Roster", "App/Models/Team/Roster.swift"),
                swift_node(NodeKind::Struct, "Roster", "App/Models/Club/Roster.swift"),
            ],
        );
        assert_eq!(
            swiftui_answer("Roster", "App/Other/Root.swift", &ctx),
            Some(("App/Models/Team/Roster.swift:Roster".into(), 0.7))
        );
    }),
    ("a_struct_nested_in_another_file_is_no_swiftui_model_answer_and_one_in_the_same_file_is", || {
        // A nested type is named bare only from inside its own file: the candidate in another file is left out.
        let ctx = ctx(
            &[
                ("App/Models/Outer.swift", "struct Outer {\n    struct Account {}\n}\n"),
                ("App/Other/Root.swift", ""),
            ],
            vec![
                swift_node(NodeKind::Struct, "Outer", "App/Models/Outer.swift"),
                hand_node(NodeKind::Struct, "Account", "Outer::Account", "App/Models/Outer.swift", Language::Swift, 2),
            ],
        );
        assert_eq!(swiftui_answer("Account", "App/Other/Root.swift", &ctx), None);
        assert_eq!(
            swiftui_answer("Account", "App/Models/Outer.swift", &ctx),
            Some(("App/Models/Outer.swift:Outer::Account".into(), 0.7))
        );
    }),
];
