use super::*;

pub(crate) const CASES: &[crate::Case] = &[
    ("swiftui_is_detected_by_a_swift_file_that_imports_it", || {
        let ctx = ctx(&[("App/Home.swift", "import SwiftUI\nstruct Home {}\n")], vec![]);
        assert_eq!(framework("swiftui").detect(&ctx), Ok(true));
    }),
    ("swiftui_is_detected_by_an_indexed_xcode_project", || {
        let ctx = ctx(&[("App.xcodeproj", "")], vec![]);
        assert_eq!(framework("swiftui").detect(&ctx), Ok(true));
    }),
    ("swiftui_is_not_detected_by_uikit_alone", || {
        let ctx = ctx(&[("App/Home.swift", "import UIKit\n")], vec![]);
        assert_eq!(framework("swiftui").detect(&ctx), Ok(false));
    }),
    ("uikit_is_detected_by_a_swift_file_that_imports_it", || {
        let ctx = ctx(&[("App/Home.swift", "import UIKit\n")], vec![]);
        assert_eq!(framework("uikit").detect(&ctx), Ok(true));
    }),
    ("uikit_is_detected_by_a_view_controller_named_without_an_import", || {
        let ctx = ctx(&[("App/Home.swift", "class Home: UIViewController {}\n")], vec![]);
        assert_eq!(framework("uikit").detect(&ctx), Ok(true));
    }),
    ("uikit_is_not_detected_by_swiftui_alone", || {
        let ctx = ctx(&[("App/Home.swift", "import SwiftUI\n")], vec![]);
        assert_eq!(framework("uikit").detect(&ctx), Ok(false));
    }),
    ("swiftui_is_detected_by_an_indexed_xcode_workspace", || {
        let ctx = ctx(&[("App.xcworkspace", "")], vec![]);
        assert_eq!(framework("swiftui").detect(&ctx), Ok(true));
    }),
    ("uikit_is_detected_by_a_uiview_subclass_named_without_an_import", || {
        // The fork's UIKit witness is the text `UIView`, which `UIViewController` also contains, so the plain subclass is a
        // witness of its own and not only through the controller's name.
        let ctx = ctx(&[("App/Card.swift", "class Card: UIView {}\n")], vec![]);
        assert_eq!(framework("uikit").detect(&ctx), Ok(true));
    }),
    ("a_view_suffix_resolves_a_struct_in_a_views_folder_at_point_eight_five", || {
        let ctx = ctx(
            &[("App/Views/HomeView.swift", "struct HomeView {}\n")],
            vec![swift_node(NodeKind::Struct, "HomeView", "App/Views/HomeView.swift")],
        );
        assert_eq!(
            swiftui_answer("HomeView", "App/Other/Root.swift", &ctx),
            Some(("App/Views/HomeView.swift:HomeView".into(), 0.85))
        );
    }),
    ("a_view_suffix_needs_a_struct_so_a_class_is_answered_by_the_model_pattern_at_point_seven", || {
        let ctx = ctx(
            &[("App/Views/HomeView.swift", "class HomeView {}\n")],
            vec![swift_node(NodeKind::Class, "HomeView", "App/Views/HomeView.swift")],
        );
        assert_eq!(
            swiftui_answer("HomeView", "App/Other/Root.swift", &ctx),
            Some(("App/Views/HomeView.swift:HomeView".into(), 0.7))
        );
    }),
    ("a_lower_case_name_is_not_a_swiftui_view_or_model", || {
        let ctx = ctx(
            &[("App/Views/homeView.swift", "struct homeView {}\n")],
            vec![swift_node(NodeKind::Struct, "homeView", "App/Views/homeView.swift")],
        );
        assert_eq!(swiftui_answer("homeView", "App/Other/Root.swift", &ctx), None);
    }),
    ("a_view_model_suffix_resolves_a_class_in_a_view_models_folder_at_point_eight_five", || {
        let ctx = ctx(
            &[("App/ViewModels/AccountViewModel.swift", "class AccountViewModel {}\n")],
            vec![swift_node(NodeKind::Class, "AccountViewModel", "App/ViewModels/AccountViewModel.swift")],
        );
        assert_eq!(
            swiftui_answer("AccountViewModel", "App/Other/Root.swift", &ctx),
            Some(("App/ViewModels/AccountViewModel.swift:AccountViewModel".into(), 0.85))
        );
    }),
];
