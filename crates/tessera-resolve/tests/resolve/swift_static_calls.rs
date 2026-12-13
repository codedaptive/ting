//! A Swift static call `Type.member()` lands on the member that type declares (fork `swift-static-calls.test.ts`).
//!
//! Not ported: the two `it.todo` cases, which have no assertion.

use std::sync::OnceLock;

use ::shared_model::EdgeKind;

use crate::support::e2e::Graph;

fn on_project_type() -> &'static Graph {
    static G: OnceLock<Graph> = OnceLock::new();
    G.get_or_init(|| {
        Graph::index(&[
            ("Sources/App/TestHelpers.swift", "enum TestHelpers { static func make() -> Int { 1 } }\n"),
            ("Sources/App/TestHelpers+Extra.swift", "extension TestHelpers { static func extra() {} }\n"),
            ("Sources/App/Use.swift", "func useMake() { _ = TestHelpers.make() }\nfunc useExtra() { TestHelpers.extra() }\n"),
            ("Sources/App/Decode.swift", "import Foundation\nfunc decode() { _ = JSONDecoder.make() }\n"),
            ("Sources/App/Builders.swift", "struct Builder { static func build() -> Builder { Builder() } }\nfinal class Factory { class func create() -> Factory { Factory() } }\nfunc useBuild() { _ = Builder.build() }\nfunc useCreate() { _ = Factory.create() }\n"),
            ("Sources/App/Proto.swift", "protocol Proto {}\nextension Proto { static func pdefault() {} }\nenum Conf: Proto {}\nfunc usePdefault() { Conf.pdefault() }\n"),
            ("Sources/App/Nested.swift", "enum Outer {\n    enum Inner { static func f() {} }\n    static func g() { Inner.f() }\n}\n"),
            ("Sources/App/Box.swift", "struct Box { func open() {} }\nfunc useBox(box: Box) { box.open() }\n"),
        ])
    })
}

fn through_supertypes() -> &'static Graph {
    static G: OnceLock<Graph> = OnceLock::new();
    G.get_or_init(|| {
        Graph::index(&[
            ("Sources/App/String+X.swift", "extension String { static func x() {} }\n"),
            ("Sources/App/User.swift", "struct User {\n    enum CodingKeys: String, CodingKey { case name }\n}\nfunc caller() { User.x() }\n"),
            ("Sources/App/Kit.swift", "enum Kit {\n    static func foo() {}\n    protocol Runner {}\n}\n"),
            ("Sources/App/Q.swift", "struct Q: Kit.Runner {}\nfunc c2() { Q.foo() }\n"),
            ("Sources/App/Kit+Run.swift", "extension Kit.Runner { static func run() {} }\nfunc c7() { Q.run() }\n"),
            ("Sources/App/View2+Y.swift", "extension View2 { static func y() {} }\n"),
            ("Sources/App/HV.swift", "struct HV: View2 {}\nfunc c3() { HV.y() }\n"),
            ("Sources/App/Deep.swift", "protocol P {}\nextension P { static func deep() {} }\nprotocol P2: P {}\nstruct S: P2 {}\nfunc c4() { S.deep() }\n"),
            ("Sources/App/Retro.swift", "protocol R {}\nextension R { static func z() {} }\nstruct T {}\nextension T: R {}\nfunc c5() { T.z() }\n"),
            ("Sources/App/Classes.swift", "class Base { class func make() -> Base { Base() } }\nclass Mid: Base {}\nfinal class Leaf: Mid {}\nfunc c6() { _ = Leaf.make() }\n"),
        ])
    })
}

fn qualified_conformance() -> &'static Graph {
    static G: OnceLock<Graph> = OnceLock::new();
    G.get_or_init(|| Graph::index(&[
        ("Sources/App/ClassKit.swift", "class Kit {\n    static func foo() {}\n    protocol Runner {}\n}\n"),
        ("Sources/App/QK.swift", "struct QK: Kit.Runner {}\nfunc classNsCaller() { QK.foo() }\n"),
        ("Sources/App/QC.swift", "class QC: Kit.Runner {}\nfunc classOnClassCaller() { QC.foo() }\n"),
        ("Sources/App/Ext+Runner.swift", "extension Ext {\n    static func bar() {}\n    protocol Runner {}\n}\n"),
        ("Sources/App/QE.swift", "struct QE: Ext.Runner {}\nfunc extNsCaller() { QE.bar() }\n"),
        ("Sources/App/QP.swift", "protocol QP: Kit.Runner {}\nstruct QS: QP {}\nfunc protoParentCaller() { QS.foo() }\n"),
        ("Sources/App/Plain.swift", "class Plain { static func plainFoo() {} }\nprotocol PlainP: Plain {}\nclass PlainC: Plain, PlainP {}\nfunc classConstraintCaller() { PlainC.plainFoo() }\n"),
        ("Sources/App/Bases.swift", "class EnumBase {\n    enum Kind { case a }\n    class func make() {}\n}\nclass EnumLeaf: EnumBase {}\nfunc enumBaseCaller() { EnumLeaf.make() }\nclass ProtoBase {\n    protocol Delegate {}\n    class func build() {}\n}\nclass ProtoLeaf: ProtoBase {}\nfunc protoBaseCaller() { ProtoLeaf.build() }\n"),
        ("Sources/App/String+RawX.swift", "extension String { static func rawX() {} }\n"),
        ("Sources/App/K.swift", "enum K: String { case a }\nfunc rawCaller() { K.rawX() }\n"),
    ]))
}

fn module_qualified() -> Graph {
    Graph::index(&[
        ("Sources/A/SHA256.swift", "import Foundation\npublic enum SHA256 { public static func hash(data: Data) -> Int { 0 } }\n"),
        ("Sources/B/UseQualified.swift", "import Foundation\nimport CryptoKit\nfunc digestQualified(d: Data) { _ = CryptoKit.SHA256.hash(data: d) }\n"),
    ])
}

pub(crate) mod receivers;
pub(crate) mod qualified;
pub(crate) mod modules;

pub(crate) const IGNORED: &[crate::Case] = &[
    // Ignored: "fork wrong: `CryptoKit.SHA256.hash` names the SDK's type (the file imports CryptoKit, not A), so no edge"
    ("rit_a_module_qualified_call_reaches_a_project_type_correct_answer", || {
        assert!(module_qualified()
            .calls_into("digestQualified", "Sources/A/")
            .is_empty());
    }),
];
