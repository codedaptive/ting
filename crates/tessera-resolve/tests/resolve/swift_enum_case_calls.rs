//! A Swift call on a project enum's case lands on that case (fork `swift-enum-case-calls.test.ts`). The `it.todo` for
//! a bare member access (`throw E.none`) has no assertion.

use crate::support::e2e::{Call, Graph};

fn expect_case_call(call: Call) {
    assert_eq!(call.kind, "enum_member", "{call:?}");
    assert_eq!(
        call.resolved_by.as_deref(),
        Some("qualified-name"),
        "{call:?}"
    );
    assert_eq!(call.confidence, Some(0.9), "{call:?}");
}

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_a_call_on_a_project_enums_case", || {
        let g = Graph::index(&[
            ("Sources/App/E.swift", "enum E: Error {\n    case bad(Int)\n    case failed(status: Int, body: String)\n    case none\n}\n"),
            ("Sources/App/Use.swift", "func f() throws { throw E.bad(1) }\nfunc makeFailed() {\n    let x = E.failed(status: 3, body: \"\")\n    _ = x\n}\n"),
            ("Sources/App/Outer.swift", "enum Outer {\n    enum Inner { case deep(String) }\n    static func g() -> Inner { Inner.deep(\"x\") }\n}\n"),
            ("Sources/App/Far.swift", "func far() { _ = Inner.deep(\"x\") }\n"),
        ]);
        expect_case_call(g.only_call("f", "Sources/App/E.swift:E::bad"));
        expect_case_call(g.only_call("makeFailed", "Sources/App/E.swift:E::failed"));
        expect_case_call(g.only_call("g", "Sources/App/Outer.swift:Outer::Inner::deep"));
        // `Inner` is bare in Far.swift, outside Outer's scope.
        let far = g.calls_from("far");
        assert!(far.iter().all(|c| !c.target.ends_with("::deep")), "{far:?}");
    }),
    ("rit_a_case_call_on_an_enum_several_modules_declare", || {
        let decl = "public enum Err: Error { case bad(Int) }\n";
        let g = Graph::index(&[
            ("Sources/A/Err.swift", decl),
            ("Sources/B/Err.swift", decl),
            (
                "Sources/B/Use.swift",
                "func useB() throws { throw Err.bad(1) }\n",
            ),
        ]);
        expect_case_call(g.only_call("useB", "Sources/B/Err.swift:Err::bad"));
    }),
    ("rit_a_case_call_the_receiver_does_not_declare", || {
        let g = Graph::index(&[
            ("Sources/App/Other.swift", "enum Other { case failure(Int) }\nenum MyErr: Error { case x(Int) }\nfunc h() -> Result<Int, Error> { Result.failure(MyErr.x(1)) }\n"),
            ("Sources/App/Base.swift", "enum Base { case a(Int) }\nstruct Leaf: Base {}\nfunc k() { _ = Leaf.a(1) }\n"),
            ("Sources/App/Root.swift", "class Root {\n    enum Kind { case a(Int) }\n}\nclass Leaf2: Root {}\nfunc k2() { _ = Leaf2.a(1) }\n"),
            ("Sources/A/P.swift", "public enum P { case x(Int) }\n"),
            ("Sources/B/P.swift", "public protocol P {}\n"),
            ("Sources/B/S.swift", "struct S: P {}\nfunc useS() { _ = S.x(1) }\n"),
        ]);
        let ends = |caller: &str, tail: &str| -> Vec<String> {
            g.calls_from(caller)
                .into_iter()
                .map(|c| c.target)
                .filter(|t| t.ends_with(tail))
                .collect()
        };
        // The project declares no `Result`; `Result.failure` is the SDK's.
        assert!(ends("h", ":Other::failure").is_empty());
        // Swift does not inherit cases: not a supertype's, nor one of an enum nested in a supertype.
        assert!(ends("k", ":Base::a").is_empty());
        assert!(ends("k2", ":Root::Kind::a").is_empty());
        // Module A's enum P and module B's protocol P share the path `P`.
        assert!(ends("useS", ":P::x").is_empty());
    }),
];
