use super::*;

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_a_call_on_a_lowercase_receiver_goes_through_the_variables_type", || {
        // `box` is useBox's parameter of type `Box`, so the call resolves through that type (the fork's 0.9 floor).
        let call = on_project_type().only_call("useBox", "Sources/App/Box.swift:Box::open");
        assert!(call.confidence.is_some_and(|c| c >= 0.9), "{call:?}");
    }),
    ("rit_a_call_on_a_project_type_lands_on_its_own_or_supplied_member", || {
        let g = on_project_type();
        g.only_call("useMake", "Sources/App/TestHelpers.swift:TestHelpers::make")
            .expect_qualified();
        // `TestHelpers.make` exists, but `JSONDecoder` is not a project type.
        assert!(g.calls_from("decode").is_empty());
        g.only_call("useBuild", "Sources/App/Builders.swift:Builder::build")
            .expect_qualified();
        g.only_call("useCreate", "Sources/App/Builders.swift:Factory::create")
            .expect_qualified();
        g.only_call(
            "useExtra",
            "Sources/App/TestHelpers+Extra.swift:TestHelpers::extra",
        )
        .expect_qualified();
        g.only_call("usePdefault", "Sources/App/Proto.swift:Proto::pdefault")
            .expect_qualified();
        g.only_call("g", "Sources/App/Nested.swift:Outer::Inner::f")
            .expect_qualified();
    }),
    ("rit_a_type_several_modules_declare", || {
        let decl = "enum DeterministicTestID { static func make() -> String { \"\" } }\n";
        let g = Graph::index(&[
            ("Tests/ATests/DeterministicTestID.swift", decl),
            ("Tests/BTests/DeterministicTestID.swift", decl),
            (
                "Tests/BTests/UseB.swift",
                "func useB() { _ = DeterministicTestID.make() }\n",
            ),
            (
                "Tests/CTests/UseC.swift",
                "func useC() { _ = DeterministicTestID.make() }\n",
            ),
            (
                "Sources/ModA/ReviewAction.swift",
                "enum ReviewAction { static func suggestions() -> [String] { [] } }\n",
            ),
            (
                "Sources/ModB/ReviewAction.swift",
                "enum ReviewAction { static func suggestions() -> [String] { [] } }\n",
            ),
            (
                "Tests/ModATests/ReviewTests.swift",
                "@testable import ModA\nfunc useReview() { _ = ReviewAction.suggestions() }\n",
            ),
        ]);
        // The caller's own module's copy.
        g.only_call(
            "useB",
            "Tests/BTests/DeterministicTestID.swift:DeterministicTestID::make",
        )
        .expect_qualified();
        // No copy nearer than another: no edge.
        assert!(g.calls_from("useC").is_empty());
        // Only ModA's copy is visible in Tests/ModATests.
        g.only_call(
            "useReview",
            "Sources/ModA/ReviewAction.swift:ReviewAction::suggestions",
        )
        .expect_qualified();
    }),
    ("rit_a_class_override_chain_gives_the_nearest_override", || {
        let g = Graph::index(&[
            ("Sources/App/Chain.swift", "class Base { class func make() -> Int { 1 } }\nclass Middle: Base { override class func make() -> Int { 2 } }\nclass Leaf: Middle {}\nfunc useLeaf() { _ = Leaf.make() }\nfunc useMiddle() { _ = Middle.make() }\n"),
            ("Sources/App/Siblings.swift", "protocol Left {}\nextension Left { static func pick() {} }\nprotocol Right {}\nextension Right { static func pick() {} }\nstruct Both: Left, Right {}\nfunc useBoth() { Both.pick() }\n"),
        ]);
        g.only_call("useLeaf", "Sources/App/Chain.swift:Middle::make")
            .expect_qualified();
        g.only_call("useMiddle", "Sources/App/Chain.swift:Middle::make")
            .expect_qualified();
        // Swift rejects `Both.pick()` as ambiguous; neither extension is the target.
        assert!(g.calls_from("useBoth").is_empty());
    }),
    ("rit_a_project_type_that_lacks_the_member_gives_no_call_to_another_types_member", || {
        let g = Graph::index(&[
            ("Sources/Tool/MyTool.swift", "struct MyTool {}\n"),
            (
                "Sources/Tool/Other.swift",
                "struct Other { static func main() {} }\n",
            ),
            ("Sources/Tool/Run.swift", "func run() { MyTool.main() }\n"),
        ]);
        assert!(g.calls_from("run").is_empty());
    }),
];
