use super::*;

pub(crate) const CASES: &[crate::Case] = &[
    ("a_store_suffix_resolves_a_class_outside_a_store_folder_because_the_folder_is_a_preference", || {
        let ctx = ctx(
            &[("App/Core/CartStore.swift", "class CartStore {}\n")],
            vec![swift_node(NodeKind::Class, "CartStore", "App/Core/CartStore.swift")],
        );
        assert_eq!(
            swiftui_answer("CartStore", "App/Other/Root.swift", &ctx),
            Some(("App/Core/CartStore.swift:CartStore".into(), 0.85))
        );
    }),
    ("a_plain_pascal_name_resolves_a_struct_in_a_models_folder_at_point_seven", || {
        let ctx = ctx(
            &[("App/Models/Account.swift", "struct Account {}\n")],
            vec![swift_node(NodeKind::Struct, "Account", "App/Models/Account.swift")],
        );
        assert_eq!(
            swiftui_answer("Account", "App/Other/Root.swift", &ctx),
            Some(("App/Models/Account.swift:Account".into(), 0.7))
        );
    }),
    ("a_candidate_in_the_reference_file_comes_before_one_in_its_directory_and_a_models_folder", || {
        let ctx = ctx(
            &[("App/Views/Root.swift", ""), ("App/Views/Other.swift", ""), ("App/Models/Session.swift", "")],
            vec![
                swift_node(NodeKind::Struct, "Session", "App/Views/Other.swift"),
                swift_node(NodeKind::Struct, "Session", "App/Models/Session.swift"),
                swift_node(NodeKind::Struct, "Session", "App/Views/Root.swift"),
            ],
        );
        assert_eq!(
            swiftui_answer("Session", "App/Views/Root.swift", &ctx),
            Some(("App/Views/Root.swift:Session".into(), 0.7))
        );
    }),
    ("a_candidate_in_the_reference_directory_comes_before_a_models_folder", || {
        let ctx = ctx(
            &[("App/Core/Session.swift", ""), ("App/Models/Session.swift", "")],
            vec![
                swift_node(NodeKind::Struct, "Session", "App/Models/Session.swift"),
                swift_node(NodeKind::Struct, "Session", "App/Core/Session.swift"),
            ],
        );
        assert_eq!(
            swiftui_answer("Session", "App/Core/Root.swift", &ctx),
            Some(("App/Core/Session.swift:Session".into(), 0.7))
        );
    }),
    ("a_models_folder_candidate_comes_before_another_folder_candidate", || {
        let ctx = ctx(
            &[("App/Lib/Session.swift", ""), ("App/Models/Session.swift", "")],
            vec![
                swift_node(NodeKind::Struct, "Session", "App/Lib/Session.swift"),
                swift_node(NodeKind::Struct, "Session", "App/Models/Session.swift"),
            ],
        );
        assert_eq!(
            swiftui_answer("Session", "App/Other/Root.swift", &ctx),
            Some(("App/Models/Session.swift:Session".into(), 0.7))
        );
    }),
    ("a_view_controller_suffix_resolves_a_class_in_a_controllers_folder_at_point_eight_five", || {
        let ctx = ctx(
            &[("App/Controllers/Settings.swift", "class SettingsViewController {}\n")],
            vec![swift_node(NodeKind::Class, "SettingsViewController", "App/Controllers/Settings.swift")],
        );
        assert_eq!(
            uikit_answer("SettingsViewController", "App/Other/Root.swift", &ctx),
            Some(("App/Controllers/Settings.swift:SettingsViewController".into(), 0.85))
        );
    }),
    ("a_uikit_view_suffix_resolves_a_class_at_point_eight_where_a_swiftui_view_would_not", || {
        let ctx = ctx(
            &[("App/Views/Profile.swift", "class ProfileView {}\n")],
            vec![swift_node(NodeKind::Class, "ProfileView", "App/Views/Profile.swift")],
        );
        assert_eq!(
            uikit_answer("ProfileView", "App/Other/Root.swift", &ctx),
            Some(("App/Views/Profile.swift:ProfileView".into(), 0.8))
        );
    }),
    ("a_cell_suffix_resolves_a_class_in_a_cells_folder_at_point_eight_five", || {
        let ctx = ctx(
            &[("App/Cells/PhotoCell.swift", "class PhotoCell {}\n")],
            vec![swift_node(NodeKind::Class, "PhotoCell", "App/Cells/PhotoCell.swift")],
        );
        assert_eq!(
            uikit_answer("PhotoCell", "App/Other/Root.swift", &ctx),
            Some(("App/Cells/PhotoCell.swift:PhotoCell".into(), 0.85))
        );
    }),
    ("a_delegate_suffix_resolves_a_protocol_at_point_eight", || {
        let ctx = ctx(
            &[("App/Lists/ListDelegate.swift", "protocol ListDelegate {}\n")],
            vec![swift_node(NodeKind::Protocol, "ListDelegate", "App/Lists/ListDelegate.swift")],
        );
        assert_eq!(
            uikit_answer("ListDelegate", "App/Other/Root.swift", &ctx),
            Some(("App/Lists/ListDelegate.swift:ListDelegate".into(), 0.8))
        );
    }),
    ("a_data_source_suffix_resolves_a_protocol_at_point_eight", || {
        let ctx = ctx(
            &[("App/Lists/ListDataSource.swift", "protocol ListDataSource {}\n")],
            vec![swift_node(NodeKind::Protocol, "ListDataSource", "App/Lists/ListDataSource.swift")],
        );
        assert_eq!(
            uikit_answer("ListDataSource", "App/Other/Root.swift", &ctx),
            Some(("App/Lists/ListDataSource.swift:ListDataSource".into(), 0.8))
        );
    }),
    ("a_delegate_suffix_needs_a_protocol_so_a_class_of_that_name_is_no_answer", || {
        let ctx = ctx(
            &[("App/Lists/ListDelegate.swift", "class ListDelegate {}\n")],
            vec![swift_node(NodeKind::Class, "ListDelegate", "App/Lists/ListDelegate.swift")],
        );
        assert_eq!(uikit_answer("ListDelegate", "App/Other/Root.swift", &ctx), None);
    }),
    ("swiftui_and_uikit_answer_only_swift_references", || {
        // The candidates are eligible for their resolver (a struct in a Views folder, a class in a Cells folder), so only
        // the language guard can stop the Objective-C reference: each Swift reference to the same node is answered.
        let ctx = ctx(
            &[
                ("App/Views/HomeView.swift", "struct HomeView {}\n"),
                ("App/Cells/PhotoCell.swift", "class PhotoCell {}\n"),
            ],
            vec![
                swift_node(NodeKind::Struct, "HomeView", "App/Views/HomeView.swift"),
                swift_node(NodeKind::Class, "PhotoCell", "App/Cells/PhotoCell.swift"),
            ],
        );
        assert_eq!(
            swiftui_answer("HomeView", "App/Other/Root.swift", &ctx),
            Some(("App/Views/HomeView.swift:HomeView".into(), 0.85))
        );
        assert_eq!(answer("swiftui", "HomeView", "Sources/Caller.m", Language::Objc, &ctx), None);
        assert_eq!(
            uikit_answer("PhotoCell", "App/Other/Root.swift", &ctx),
            Some(("App/Cells/PhotoCell.swift:PhotoCell".into(), 0.85))
        );
        assert_eq!(answer("uikit", "PhotoCell", "Sources/Caller.m", Language::Objc, &ctx), None);
    }),
];
