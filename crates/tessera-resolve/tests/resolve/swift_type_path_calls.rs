//! A Swift call through a type path lands on the type the path names (fork `swift-type-path-calls.test.ts`).

use ::shared_model::EdgeKind;

use crate::support::e2e::Graph;

const API: &str = "enum API {}
extension API {
    enum PackageController {
        enum GetRoute {
            static func query(on db: Int) -> Int { db }
            static func query(on db: Int, limit: Int) -> Int { db + limit }
        }
        struct Model { let name: String }
    }
}
extension API.PackageController {
    enum ShowRoute {
        static func query(on db: Int) -> Int { db }
    }
}
extension API.DependencyController.GetRoute {
    static func query(on db: Int) -> Int { db }
}
extension API {
    enum DependencyController {
        enum GetRoute {}
        static func inside() -> Int { PackageController.GetRoute.query(on: 0) }
    }
}
";

const OTHER: &str = "enum Other { static func query(on db: Int) -> Int { db } }
enum Gitlab { enum Error: Swift.Error { case requestFailed(status: Int) } }
enum Remote { enum Error: Swift.Error { case requestFailed(status: Int) } }
struct Detail {}
enum Screens {
    @Reducer
    enum Path { case detail(Detail) }
}
enum Zed { enum GetRoute { static func query(on db: Int) -> Int { db } } }
enum Yon { enum GetRoute { static func query(on db: Int) -> Int { db } } }
";

const BASICS: &str = "struct BasicsView {}
struct ObservableBasicsView {}
extension BasicsView { struct Feature {} }
extension ObservableBasicsView { struct Feature {} }
extension BasicsView.Feature { struct State {} }
extension ObservableBasicsView.Feature { struct State {} }
";

const HEALTH: &str = "import Foundation
enum Health {
    static func one() -> Int { API.PackageController.GetRoute.query(on: 1) }
    static func two() -> Int {
        API.PackageController.GetRoute
            .query(on: 2)
    }
    static func three() -> Int { Other.query(on: 3) }
    static func four() -> Int { API.PackageController.ShowRoute.query(on: 4) }
    static func five() -> Int { API.DependencyController.GetRoute.query(on: 5) }
    static func six() -> API.PackageController.Model { API.PackageController.Model(name: \"x\") }
    static func seven() -> Int { App.Zed.GetRoute.query(on: 7) }
    static func eight() -> Int { Missing.Thing.query(on: 8) }
    static func nine() -> Int { API.PackageController.GetRoute.nothing(on: 9) }
    static func ten() throws { throw Gitlab.Error.requestFailed(status: 10) }
    static func eleven() { _ = Screens.Path.State.detail(Detail()) }
    static func twelve() { _ = ObservableBasicsView.Feature.State() }
}
";

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_a_call_through_a_type_path_lands_on_the_type_the_path_names_or_nowhere", || {
        let g = Graph::index(&[
            ("Sources/App/API.swift", API),
            ("Sources/App/Other.swift", OTHER),
            ("Sources/App/Basics.swift", BASICS),
            ("Sources/App/Health.swift", HEALTH),
        ]);
        let reached = |caller: &str| g.reached(caller, &[EdgeKind::Calls, EdgeKind::Instantiates]);
        // The first declared of GetRoute's two overloads.
        assert_eq!(
            reached("one"),
            ["API::PackageController::GetRoute::query:5"]
        );
        assert_eq!(
            reached("two"),
            ["API::PackageController::GetRoute::query:5"]
        );
        assert_eq!(reached("three"), ["Other::query:1"]);
        // Declared in `extension API.PackageController { enum ShowRoute … }`.
        assert_eq!(reached("four"), ["PackageController::ShowRoute::query:13"]);
        // Declared in `extension API.DependencyController.GetRoute { … }`.
        assert_eq!(reached("five"), ["GetRoute::query:17"]);
        // A nested type's initializer.
        assert_eq!(reached("six"), ["API::PackageController::Model:8"]);
        // A module qualifier.
        assert_eq!(reached("seven"), ["Zed::GetRoute::query:9"]);
        // No such type (eight) or no such member (nine): no call, not some other type's `query`.
        assert!(reached("eight").is_empty());
        assert!(reached("nine").is_empty());
        // A case with associated values.
        assert_eq!(reached("ten"), ["Gitlab::Error::requestFailed:2"]);
        // The case a TCA `@Reducer enum` generates its State from.
        assert!(reached("eleven").contains(&"Screens::Path::detail:7".to_string()));
        // Two types share the qualified name `Feature::State`; the extension each is declared in tells them apart.
        assert_eq!(reached("twelve"), ["Feature::State:6"]);
        // Shortened inside its namespace.
        assert_eq!(
            reached("inside"),
            ["API::PackageController::GetRoute::query:5"]
        );
    }),
];
