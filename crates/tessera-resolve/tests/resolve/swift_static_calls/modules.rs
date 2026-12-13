use super::*;

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_a_call_sees_only_the_modules_its_file_can_see", || {
        let g = Graph::index(&[
            ("Sources/A/SHA256.swift", "import Foundation\npublic enum SHA256 { public static func hash(data: Data) -> Int { 0 } }\n"),
            ("Sources/B/UseCrypto.swift", "import Foundation\nimport CryptoKit\nfunc digest(d: Data) { _ = SHA256.hash(data: d) }\n"),
            ("Sources/C/UseA.swift", "import Foundation\nimport A\nfunc useImported(d: Data) { _ = SHA256.hash(data: d) }\n"),
            ("Tests/ATests/T.swift", "import Foundation\n@testable import A\nfunc useTestable(d: Data) { _ = SHA256.hash(data: d) }\n"),
            ("Sources/A/Same.swift", "import Foundation\nfunc useSameModule(d: Data) { _ = SHA256.hash(data: d) }\n"),
            ("apps/x/App.swift", "func useApp(d: Data) { _ = SHA256.hash(data: d) }\n"),
            ("Sources/A/Tok.swift", "enum Tok { static func make() {} }\n"),
            ("Sources/D/Tok.swift", "enum Tok { static func make() {} }\n"),
            ("Sources/C/UseTok.swift", "import D\nfunc useTok() { Tok.make() }\n"),
        ]);
        assert!(g.calls_into("digest", "Sources/A/").is_empty());
        g.only_call("useImported", "Sources/A/SHA256.swift:SHA256::hash")
            .expect_qualified();
        g.only_call("useTestable", "Sources/A/SHA256.swift:SHA256::hash")
            .expect_qualified();
        g.only_call("useSameModule", "Sources/A/SHA256.swift:SHA256::hash")
            .expect_qualified();
        assert!(g.calls_into("useApp", "Sources/A/").is_empty());
        g.only_call("useTok", "Sources/D/Tok.swift:Tok::make")
            .expect_qualified();
    }),
    ("rit_a_call_sees_the_modules_an_import_re_exports", || {
        let g = Graph::index(&[
            (
                "Sources/Core/CoreType.swift",
                "public enum CoreType { public static func member() {} }\n",
            ),
            ("Sources/Facade/Exports.swift", "@_exported import Core\n"),
            (
                "Sources/App/UseFacade.swift",
                "import Facade\nfunc useFacade() { CoreType.member() }\n",
            ),
            ("Sources/Gate/Exports.swift", "@_exported import Core\n"),
            (
                "Sources/Gate/UseOwn.swift",
                "func useOwnExport() { CoreType.member() }\n",
            ),
            ("Sources/Outer/Exports.swift", "@_exported import Facade\n"),
            (
                "Sources/Chain/UseOuter.swift",
                "import Outer\nfunc useOuter() { CoreType.member() }\n",
            ),
            ("Sources/Plain/Imports.swift", "import Core\n"),
            (
                "Sources/Leaf/UsePlain.swift",
                "import Plain\nfunc usePlain() { CoreType.member() }\n",
            ),
        ]);
        let core = "Sources/Core/CoreType.swift:CoreType::member";
        g.only_call("useFacade", core).expect_qualified();
        g.only_call("useOwnExport", core).expect_qualified();
        g.only_call("useOuter", core).expect_qualified();
        assert!(g.calls_into("usePlain", "Sources/Core/").is_empty());
    }),
    ("rit_a_copy_in_no_module_wins_only_where_it_wins_with_every_copy_kept", || {
        let trap = Graph::index(&[
            (
                "Sources/Kit/Thing.swift",
                "enum Thing { static func make() {} }\n",
            ),
            (
                "Plugins/Other/Thing.swift",
                "enum Thing { static func make() {} }\n",
            ),
            (
                "Sources/App/UseThing.swift",
                "func useThingMake() { Thing.make() }\nfunc useThingOther() { Thing.other() }\n",
            ),
        ]);
        assert!(trap
            .edges_of_kinds("useThingMake", "make", &[EdgeKind::Calls])
            .is_empty());
        assert!(trap
            .edges_of_kinds("useThingOther", "Thing", &[EdgeKind::References])
            .is_empty());
        let ok = Graph::index(&[
            (
                "Other/Sources/Kit/Thing.swift",
                "enum Thing { static func make() {} }\n",
            ),
            (
                "Sources/Thing.swift",
                "enum Thing { static func make() {} }\n",
            ),
            (
                "Sources/App/UseThing.swift",
                "func useThingMake() { Thing.make() }\nfunc useThingOther() { Thing.other() }\n",
            ),
        ]);
        ok.only_call("useThingMake", "Sources/Thing.swift:Thing::make")
            .expect_qualified();
        assert_eq!(
            ok.edges_of_kinds("useThingOther", "Thing", &[EdgeKind::References]),
            ["references -> Sources/Thing.swift"]
        );
    }),
    // Fork wrong (its `it.fails`): the type-path resolver does not apply the module rule, so the SDK call reaches A's
    // SHA256. This pins the fork's answer.
    ("rit_a_module_qualified_call_reaches_a_project_type_fork_answer", || {
        assert_eq!(
            module_qualified().calls_into("digestQualified", "Sources/A/"),
            ["Sources/A/SHA256.swift:SHA256::hash"]
        );
    }),
];
