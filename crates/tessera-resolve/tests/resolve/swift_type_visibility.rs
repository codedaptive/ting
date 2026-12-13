//! Where a Swift reference to a type lands (fork `swift-type-visibility.test.ts`).

use crate::support::e2e::Graph;

fn matching(all: &[String], pattern: &str) -> Vec<String> {
    all.iter()
        .filter(|e| e.contains(pattern))
        .cloned()
        .collect()
}

fn extension_project() -> Graph {
    Graph::index(&[
        ("App/DesignSystem/Card.swift", "import SwiftUI\nextension View {\n    func cardStyle() -> some View { padding() }\n}\n"),
        ("App/DesignSystem/Text+Style.swift", "import SwiftUI\nextension Text {\n    func headline() -> Text { bold() }\n}\n"),
        ("App/Models/Account.swift", "struct Account {\n    let id: String\n}\n"),
        ("App/Other/Account+Display.swift", "extension Account {\n    var display: String { id }\n}\nstruct AccountRow {\n    let account: Account\n}\n"),
        ("App/Home/HomeView.swift", "import SwiftUI\nstruct HomeView: View {\n    @State private var count = 0\n    var last: Result<Int, LoadError>?\n    var body: some View {\n        Text(\"Hello\").headline()\n    }\n}\nfunc makeHome() -> some View {\n    HomeView().cardStyle()\n}\nenum LoadError: Error {\n    case offline\n}\n"),
        ("App/Home/ListViewModel.swift", "public final class ListViewModel {\n    public enum State { case loading, loaded }\n    public struct Result { let ok: Bool }\n    var state: State = .loading\n    var latest: Result?\n}\n"),
    ])
}

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_a_type_the_project_only_extends_stays_unresolved", || {
        let all = extension_project().callees();
        let hits: Vec<_> = all
            .iter()
            .filter(|e| e.contains(" -> View (") || e.contains(" -> Text ("))
            .collect();
        assert!(hits.is_empty(), "{hits:?}");
    }),
    ("rit_a_reference_moves_from_a_types_extension_to_its_declaration", || {
        let all = extension_project().callees();
        assert_eq!(
            matching(&all, " -> Account ("),
            ["references AccountRow -> Account (Account.swift:1)"]
        );
    }),
    ("rit_a_nested_type_stays_in_its_parents_scope", || {
        let all = extension_project().callees();
        let hits: Vec<String> = all
            .iter()
            .filter(|e| e.contains("ListViewModel::State") || e.contains("ListViewModel::Result"))
            .cloned()
            .collect();
        assert_eq!(
            hits,
            [
                "references ListViewModel -> ListViewModel::Result (ListViewModel.swift:3)",
                "references ListViewModel -> ListViewModel::State (ListViewModel.swift:2)",
            ]
        );
    }),
    ("rit_an_sdk_types_extension_members_still_resolve_on_a_conforming_type", || {
        let all = extension_project().callees();
        assert!(
            all.contains(&"calls makeHome -> View::cardStyle (Card.swift:3)".to_string()),
            "{all:#?}"
        );
        assert!(
            all.contains(&"calls HomeView::body -> Text::headline (Text+Style.swift:3)".to_string())
        );
    }),
    ("rit_the_scopes_that_can_name_a_nested_type_bare", || {
        let all = Graph::index(&[
            ("Sources/Core/Channel.swift", "class BaseChannel {\n    enum ReadResult { case some, none }\n}\nfinal class StreamChannel: BaseChannel {\n    var last: ReadResult?\n}\n"),
            ("Sources/Core/Future.swift", "struct Future<Value> {\n    struct Isolated { let id: Int }\n}\nstruct Waiter {\n    var isolated: Future<Int>.Isolated?\n}\n"),
            ("Sources/Core/Socket.swift", "enum Socket {\n    struct Option { let raw: Int }\n}\nextension Socket.Option {\n    static let none: Option = Option(raw: 0)\n}\n"),
        ])
        .callees();
        // A subclass names its superclass's nested type bare.
        let channel = "references StreamChannel -> BaseChannel::ReadResult (Channel.swift:2)";
        assert!(all.contains(&channel.to_string()), "{all:#?}");
        // `Future<Int>.Isolated`: the generic argument is not part of the path.
        let waiter = "references Waiter -> Future::Isolated (Future.swift:2)";
        assert!(all.contains(&waiter.to_string()), "{all:#?}");
        // Inside `extension Socket.Option`, `Option` is the type itself.
        assert_eq!(
            matching(&all, " -> Socket::Option "),
            ["instantiates Option -> Socket::Option (Socket.swift:2)"]
        );
    }),
    ("rit_a_qualified_type_name_lands_on_the_type_on_that_path", || {
        let all = Graph::index(&[
            ("Sources/App/Models/Build.swift", "import Foundation\nfinal class Build {\n    typealias Id = UUID\n}\n"),
            ("Sources/App/Models/Package.swift", "import Foundation\nfinal class Package {\n    typealias Id = UUID\n}\n"),
            ("Sources/App/Controllers/API.swift", "enum API {}\nextension API {\n    enum PackageController {\n        struct Model { let name: String }\n    }\n}\n"),
            ("Sources/App/Views/Other.swift", "enum Other {\n    struct Model { let name: String }\n}\n"),
            ("Sources/App/Commands/Trigger.swift", "struct Trigger {\n    let build: Build.Id\n    let package: Package.Id\n}\nfunc makeModel() {\n    let m = API.PackageController.Model(name: \"x\")\n    _ = m\n}\n"),
        ])
        .callees();
        // The index keeps both as a ref named `Id`; the site says which.
        assert_eq!(
            matching(&all, "references Trigger -> "),
            [
                "references Trigger -> Build (Build.swift:2)",
                "references Trigger -> Build::Id (Build.swift:3)",
                "references Trigger -> Package (Package.swift:2)",
                "references Trigger -> Package::Id (Package.swift:3)",
            ]
        );
        // A construction's column is the chain's start: `API.PackageController.Model(`.
        assert_eq!(
            matching(&all, "instantiates makeModel"),
            ["instantiates makeModel -> API::PackageController::Model (API.swift:4)"]
        );
    }),
];
