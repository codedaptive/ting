// codechi:test rit
//! The SwiftUI and UIKit framework resolvers (fork `src/resolution/frameworks/swift.ts`, the `swiftui` and `uikit`
//! resolvers' detection, suffix, kind and folder branches; and `swiftui-viewer-noise.test.ts`, the part that is
//! resolution: a view is indexed once). Convention answers are read directly from each resolver, using hand-made or
//! kernel-extracted nodes; the driver composition separately checks that view and app structs are indexed once.
//!
//! Not ported: the viewer's entry-point and ui-server assertions, which are not resolution. SwiftUI and UIKit use the
//! trait's empty extraction result; their kernel nodes need no framework duplicates.

use ::extract::extract_file;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::context::ResolutionContext;
use ::resolve::frameworks::FrameworkRegistry;
use ::resolve::frameworks::FrameworkResolver;
use ::resolve::rust::RustMemo;
use ::resolve_base::types::ResolvedBy;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::shared::ReferenceKind;
use ::shared::Visibility;

use crate::frameworks_support::{hand_node, reference, Project};

fn swift_node(kind: NodeKind, name: &str, file: &str) -> Node {
    hand_node(kind, name, name, file, Language::Swift, 1)
}

fn ctx(files: &[(&str, &str)], nodes: Vec<Node>) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    for (path, content) in files {
        ctx.add_file(path, content);
    }
    for n in nodes {
        ctx.add_node(n);
    }
    ctx
}

fn framework(name: &str) -> std::sync::Arc<dyn FrameworkResolver> {
    FrameworkRegistry::default()
        .get(name)
        .unwrap_or_else(|| panic!("the {name} resolver"))
}

/// The answer `framework` gives a reference to `name` written in `language` from `file`: `file:qualified name` and the
/// confidence, or nothing.
fn answer(framework_name: &str, name: &str, file: &str, language: Language, ctx: &MemoryContext) -> Option<(String, f64)> {
    let r = reference(
        "fn:caller",
        name,
        ReferenceKind::Edge(EdgeKind::References),
        language,
        file,
        1,
    );
    let found = framework(framework_name).resolve(&r, ctx, &RustMemo::default())?;
    let node = ctx.get_node_by_id(&found.target_node_id)?;
    Some((format!("{}:{}", node.file_path, node.qualified_name), found.confidence))
}

fn swiftui_answer(name: &str, from: &str, ctx: &MemoryContext) -> Option<(String, f64)> {
    answer("swiftui", name, from, Language::Swift, ctx)
}

fn uikit_answer(name: &str, from: &str, ctx: &MemoryContext) -> Option<(String, f64)> {
    answer("uikit", name, from, Language::Swift, ctx)
}

#[test]
fn swiftui_is_detected_by_a_swift_file_that_imports_it() {
    let ctx = ctx(&[("App/Home.swift", "import SwiftUI\nstruct Home {}\n")], vec![]);
    assert_eq!(framework("swiftui").detect(&ctx), Ok(true));
}

#[test]
fn swiftui_is_detected_by_an_indexed_xcode_project() {
    let ctx = ctx(&[("App.xcodeproj", "")], vec![]);
    assert_eq!(framework("swiftui").detect(&ctx), Ok(true));
}

#[test]
fn swiftui_is_not_detected_by_uikit_alone() {
    let ctx = ctx(&[("App/Home.swift", "import UIKit\n")], vec![]);
    assert_eq!(framework("swiftui").detect(&ctx), Ok(false));
}

#[test]
fn uikit_is_detected_by_a_swift_file_that_imports_it() {
    let ctx = ctx(&[("App/Home.swift", "import UIKit\n")], vec![]);
    assert_eq!(framework("uikit").detect(&ctx), Ok(true));
}

#[test]
fn uikit_is_detected_by_a_view_controller_named_without_an_import() {
    let ctx = ctx(&[("App/Home.swift", "class Home: UIViewController {}\n")], vec![]);
    assert_eq!(framework("uikit").detect(&ctx), Ok(true));
}

#[test]
fn uikit_is_not_detected_by_swiftui_alone() {
    let ctx = ctx(&[("App/Home.swift", "import SwiftUI\n")], vec![]);
    assert_eq!(framework("uikit").detect(&ctx), Ok(false));
}

#[test]
fn swiftui_is_detected_by_an_indexed_xcode_workspace() {
    let ctx = ctx(&[("App.xcworkspace", "")], vec![]);
    assert_eq!(framework("swiftui").detect(&ctx), Ok(true));
}

#[test]
fn uikit_is_detected_by_a_uiview_subclass_named_without_an_import() {
    // The fork's UIKit witness is the text `UIView`, which `UIViewController` also contains, so the plain subclass is a
    // witness of its own and not only through the controller's name.
    let ctx = ctx(&[("App/Card.swift", "class Card: UIView {}\n")], vec![]);
    assert_eq!(framework("uikit").detect(&ctx), Ok(true));
}

#[test]
fn a_view_suffix_resolves_a_struct_in_a_views_folder_at_point_eight_five() {
    let ctx = ctx(
        &[("App/Views/HomeView.swift", "struct HomeView {}\n")],
        vec![swift_node(NodeKind::Struct, "HomeView", "App/Views/HomeView.swift")],
    );
    assert_eq!(
        swiftui_answer("HomeView", "App/Other/Root.swift", &ctx),
        Some(("App/Views/HomeView.swift:HomeView".into(), 0.85))
    );
}

#[test]
fn a_view_suffix_needs_a_struct_so_a_class_is_answered_by_the_model_pattern_at_point_seven() {
    let ctx = ctx(
        &[("App/Views/HomeView.swift", "class HomeView {}\n")],
        vec![swift_node(NodeKind::Class, "HomeView", "App/Views/HomeView.swift")],
    );
    assert_eq!(
        swiftui_answer("HomeView", "App/Other/Root.swift", &ctx),
        Some(("App/Views/HomeView.swift:HomeView".into(), 0.7))
    );
}

#[test]
fn a_lower_case_name_is_not_a_swiftui_view_or_model() {
    let ctx = ctx(
        &[("App/Views/homeView.swift", "struct homeView {}\n")],
        vec![swift_node(NodeKind::Struct, "homeView", "App/Views/homeView.swift")],
    );
    assert_eq!(swiftui_answer("homeView", "App/Other/Root.swift", &ctx), None);
}

#[test]
fn a_view_model_suffix_resolves_a_class_in_a_view_models_folder_at_point_eight_five() {
    let ctx = ctx(
        &[("App/ViewModels/AccountViewModel.swift", "class AccountViewModel {}\n")],
        vec![swift_node(NodeKind::Class, "AccountViewModel", "App/ViewModels/AccountViewModel.swift")],
    );
    assert_eq!(
        swiftui_answer("AccountViewModel", "App/Other/Root.swift", &ctx),
        Some(("App/ViewModels/AccountViewModel.swift:AccountViewModel".into(), 0.85))
    );
}

#[test]
fn a_store_suffix_resolves_a_class_outside_a_store_folder_because_the_folder_is_a_preference() {
    let ctx = ctx(
        &[("App/Core/CartStore.swift", "class CartStore {}\n")],
        vec![swift_node(NodeKind::Class, "CartStore", "App/Core/CartStore.swift")],
    );
    assert_eq!(
        swiftui_answer("CartStore", "App/Other/Root.swift", &ctx),
        Some(("App/Core/CartStore.swift:CartStore".into(), 0.85))
    );
}

#[test]
fn a_plain_pascal_name_resolves_a_struct_in_a_models_folder_at_point_seven() {
    let ctx = ctx(
        &[("App/Models/Account.swift", "struct Account {}\n")],
        vec![swift_node(NodeKind::Struct, "Account", "App/Models/Account.swift")],
    );
    assert_eq!(
        swiftui_answer("Account", "App/Other/Root.swift", &ctx),
        Some(("App/Models/Account.swift:Account".into(), 0.7))
    );
}

#[test]
fn a_candidate_in_the_reference_file_comes_before_one_in_its_directory_and_a_models_folder() {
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
}

#[test]
fn a_candidate_in_the_reference_directory_comes_before_a_models_folder() {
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
}

#[test]
fn a_models_folder_candidate_comes_before_another_folder_candidate() {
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
}

#[test]
fn a_view_controller_suffix_resolves_a_class_in_a_controllers_folder_at_point_eight_five() {
    let ctx = ctx(
        &[("App/Controllers/Settings.swift", "class SettingsViewController {}\n")],
        vec![swift_node(NodeKind::Class, "SettingsViewController", "App/Controllers/Settings.swift")],
    );
    assert_eq!(
        uikit_answer("SettingsViewController", "App/Other/Root.swift", &ctx),
        Some(("App/Controllers/Settings.swift:SettingsViewController".into(), 0.85))
    );
}

#[test]
fn a_uikit_view_suffix_resolves_a_class_at_point_eight_where_a_swiftui_view_would_not() {
    let ctx = ctx(
        &[("App/Views/Profile.swift", "class ProfileView {}\n")],
        vec![swift_node(NodeKind::Class, "ProfileView", "App/Views/Profile.swift")],
    );
    assert_eq!(
        uikit_answer("ProfileView", "App/Other/Root.swift", &ctx),
        Some(("App/Views/Profile.swift:ProfileView".into(), 0.8))
    );
}

#[test]
fn a_cell_suffix_resolves_a_class_in_a_cells_folder_at_point_eight_five() {
    let ctx = ctx(
        &[("App/Cells/PhotoCell.swift", "class PhotoCell {}\n")],
        vec![swift_node(NodeKind::Class, "PhotoCell", "App/Cells/PhotoCell.swift")],
    );
    assert_eq!(
        uikit_answer("PhotoCell", "App/Other/Root.swift", &ctx),
        Some(("App/Cells/PhotoCell.swift:PhotoCell".into(), 0.85))
    );
}

#[test]
fn a_delegate_suffix_resolves_a_protocol_at_point_eight() {
    let ctx = ctx(
        &[("App/Lists/ListDelegate.swift", "protocol ListDelegate {}\n")],
        vec![swift_node(NodeKind::Protocol, "ListDelegate", "App/Lists/ListDelegate.swift")],
    );
    assert_eq!(
        uikit_answer("ListDelegate", "App/Other/Root.swift", &ctx),
        Some(("App/Lists/ListDelegate.swift:ListDelegate".into(), 0.8))
    );
}

#[test]
fn a_data_source_suffix_resolves_a_protocol_at_point_eight() {
    let ctx = ctx(
        &[("App/Lists/ListDataSource.swift", "protocol ListDataSource {}\n")],
        vec![swift_node(NodeKind::Protocol, "ListDataSource", "App/Lists/ListDataSource.swift")],
    );
    assert_eq!(
        uikit_answer("ListDataSource", "App/Other/Root.swift", &ctx),
        Some(("App/Lists/ListDataSource.swift:ListDataSource".into(), 0.8))
    );
}

#[test]
fn a_delegate_suffix_needs_a_protocol_so_a_class_of_that_name_is_no_answer() {
    let ctx = ctx(
        &[("App/Lists/ListDelegate.swift", "class ListDelegate {}\n")],
        vec![swift_node(NodeKind::Class, "ListDelegate", "App/Lists/ListDelegate.swift")],
    );
    assert_eq!(uikit_answer("ListDelegate", "App/Other/Root.swift", &ctx), None);
}

#[test]
fn swiftui_and_uikit_answer_only_swift_references() {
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
}

#[test]
fn swiftui_and_uikit_extract_no_nodes_and_no_references() {
    let source = "import SwiftUI\nstruct HomeView: View {\n    var body: some View { Text(\"Home\") }\n}\n";
    for name in ["swiftui", "uikit"] {
        let found = framework(name).extract("App/HomeView.swift", source);
        assert!(found.nodes.is_empty(), "{name} extracts nodes");
        assert!(found.references.is_empty(), "{name} extracts references");
    }
}

#[test]
fn a_swiftui_view_is_indexed_once_as_its_struct() {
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
}

#[test]
fn a_manager_suffix_resolves_a_class_in_a_managers_folder_at_point_eight_five() {
    let ctx = ctx(
        &[("App/Managers/SessionManager.swift", "class SessionManager {}\n")],
        vec![swift_node(NodeKind::Class, "SessionManager", "App/Managers/SessionManager.swift")],
    );
    assert_eq!(
        swiftui_answer("SessionManager", "App/Other/Root.swift", &ctx),
        Some(("App/Managers/SessionManager.swift:SessionManager".into(), 0.85))
    );
}

#[test]
fn a_protocol_named_like_a_view_is_no_swiftui_answer() {
    // The view pattern takes a struct, and the model pattern takes a struct or a class: a protocol is neither.
    let ctx = ctx(
        &[("App/Views/HomeView.swift", "protocol HomeView {}\n")],
        vec![swift_node(NodeKind::Protocol, "HomeView", "App/Views/HomeView.swift")],
    );
    assert_eq!(swiftui_answer("HomeView", "App/Other/Root.swift", &ctx), None);
}

#[test]
fn a_plain_pascal_name_outside_every_preferred_folder_is_still_answered_at_point_seven() {
    // The model folders are a preference: with no candidate in one, the first candidate of the kind is the answer.
    let ctx = ctx(
        &[("App/Lib/Account.swift", "struct Account {}\n")],
        vec![swift_node(NodeKind::Struct, "Account", "App/Lib/Account.swift")],
    );
    assert_eq!(
        swiftui_answer("Account", "App/Other/Root.swift", &ctx),
        Some(("App/Lib/Account.swift:Account".into(), 0.7))
    );
}

#[test]
fn two_candidates_of_equal_rank_give_the_first_one_the_context_lists() {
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
}

#[test]
fn a_struct_nested_in_another_file_is_no_swiftui_model_answer_and_one_in_the_same_file_is() {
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
}

/// The kernel's nodes for each Swift file, in one context, with their source ranges, visibility and qualified names.
/// Nodes are inserted in `files` order; the context's indexed-file listing is separately sorted.
fn indexed(files: &[(&str, &str)]) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    for (path, content) in files {
        let found = extract_file(path, content, Language::Swift)
            .unwrap_or_else(|e| panic!("extracting {path}: {e:?}"));
        ctx.add_file(path, content);
        for n in found.nodes {
            ctx.add_node(n);
        }
    }
    ctx
}

/// A struct declared inside `build`'s body, on line 2; the body spans lines 1 to 4.
const LOCAL_VIEW: &str = "func build() {\n    struct HomeView {}\n    _ = HomeView()\n}\n";

#[test]
fn a_swift_view_declared_inside_a_function_is_no_answer_outside_it_and_answers_inside_it() {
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
}

/// A private struct in the Models folder, and the same struct without the modifier.
const PRIVATE_MODEL: &str = "private struct Account {}\n";
const OPEN_MODEL: &str = "struct Account {}\n";

#[test]
fn a_private_swift_struct_is_no_answer_across_files_and_answers_in_its_own_file() {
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
}

#[test]
fn a_view_in_the_conventional_screens_folder_wins_over_an_earlier_copy_in_another_folder() {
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
}
