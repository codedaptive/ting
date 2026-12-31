// codechi:test rit
//! A Swift static call `Type.member()` lands on the member that type declares (fork `swift-static-calls.test.ts`).
//!
//! Not ported: the two `it.todo` cases, which have no assertion.

use std::sync::OnceLock;

use ::shared::EdgeKind;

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

#[test]
fn rit_a_call_on_a_lowercase_receiver_goes_through_the_variables_type() {
    // `box` is useBox's parameter of type `Box`, so the call resolves through that type (the fork's 0.9 floor).
    let call = on_project_type().only_call("useBox", "Sources/App/Box.swift:Box::open");
    assert!(call.confidence.is_some_and(|c| c >= 0.9), "{call:?}");
}

#[test]
fn rit_a_call_on_a_project_type_lands_on_its_own_or_supplied_member() {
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
}

#[test]
fn rit_a_type_several_modules_declare() {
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
}

#[test]
fn rit_a_class_override_chain_gives_the_nearest_override() {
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
}

#[test]
fn rit_a_project_type_that_lacks_the_member_gives_no_call_to_another_types_member() {
    let g = Graph::index(&[
        ("Sources/Tool/MyTool.swift", "struct MyTool {}\n"),
        (
            "Sources/Tool/Other.swift",
            "struct Other { static func main() {} }\n",
        ),
        ("Sources/Tool/Run.swift", "func run() { MyTool.main() }\n"),
    ]);
    assert!(g.calls_from("run").is_empty());
}

#[test]
fn rit_overloads_in_a_type_and_its_extensions() {
    let g = Graph::index(&[
        ("Sources/Kit/Cache.swift", "public enum Cache {\n    public static func entryNames(inPackage package: Int) -> [String] { [] }\n}\npublic enum Store {\n    public static func load(path: Int) {}\n}\n"),
        ("Sources/App/Cache+Descriptor.swift", "import Kit\nextension Cache {\n    static func entryNames(descriptor: Int) -> [String] { [] }\n}\n"),
        ("Sources/App/Store+Name.swift", "import Kit\nextension Kit.Store {\n    static func load(name: String) {}\n}\n"),
        ("Sources/App/Use.swift", "import Kit\nfunc useDescriptor() { _ = Cache.entryNames(descriptor: 1) }\nfunc usePackage() { _ = Cache.entryNames(inPackage: 1) }\nfunc useName() { Store.load(name: \"\") }\nfunc useTag() { _ = Cache.entryNames(tag: 1) }\n"),
        ("Plugins/Other/Cache.swift", "enum Cache {\n    static func entryNames(inPackage package: Int) -> [String] { [] }\n}\n"),
        ("Plugins/Other/Cache+Tag.swift", "extension Cache {\n    static func entryNames(tag: Int) -> [String] { [] }\n}\n"),
    ]);
    g.only_call(
        "useDescriptor",
        "Sources/App/Cache+Descriptor.swift:Cache::entryNames",
    )
    .expect_qualified();
    g.only_call("usePackage", "Sources/Kit/Cache.swift:Cache::entryNames")
        .expect_qualified();
    // `extension Kit.Store` names the same type as `enum Store` in Sources/Kit.
    g.only_call("useName", "Sources/App/Store+Name.swift:Store::load")
        .expect_qualified();
    // Only Plugins/Other's extension spells `tag:`, and it extends that module's Cache.
    assert!(g.calls_into("useTag", "Plugins/").is_empty());
}

#[test]
fn rit_a_type_member_that_is_not_a_method() {
    let g = Graph::index(&[
        ("Sources/Store/Predicate.swift", "indirect enum Pred {\n    case isTrue\n    case literal(Pred)\n}\n"),
        ("Sources/Store/Schema.swift", "extension Pred {\n    func sql() -> String { Self.render(self) }\n    private static func render(_ p: Pred) -> String {\n        func literal(_ v: Int) -> String { String(v) }\n        return literal(1)\n    }\n}\n"),
        ("Tests/StoreTests/PredTests.swift", "@testable import Store\nfunc usePred() { _ = Pred.literal(.isTrue) }\n"),
        ("Sources/Kernel/SHA256.swift", "public enum SHA256 {\n    public static func hash(_ bytes: [UInt8]) -> [UInt8] { bytes }\n}\n"),
        ("Sources/App/Digest.swift", "import CryptoKit\nimport Foundation\nfunc digest(_ d: Data) { _ = SHA256.hash(data: d) }\n"),
    ]);
    // `render`'s local `literal` is no member of Pred; the call lands on the case.
    let calls = g.calls_from("usePred");
    assert!(
        calls.iter().all(|c| !c.target.contains("::render::")),
        "{calls:?}"
    );
    g.only_call("usePred", "Sources/Store/Predicate.swift:Pred::literal")
        .expect_qualified();
    // Digest.swift imports CryptoKit, not Kernel, so its SHA256 is CryptoKit's.
    assert!(g.calls_from("digest").is_empty());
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

#[test]
fn rit_a_call_through_a_types_supertypes() {
    let g = through_supertypes();
    // `String` is CodingKeys' raw type, not a supertype of User.
    assert!(g
        .calls_into("caller", "Sources/App/String+X.swift:")
        .is_empty());
    // The namespace a module-qualified conformance names is no supertype.
    assert!(g.calls_into("c2", "Sources/App/Kit.swift:").is_empty());
    g.only_call("c3", "Sources/App/View2+Y.swift:View2::y")
        .expect_qualified();
    g.only_call("c4", "Sources/App/Deep.swift:P::deep")
        .expect_qualified();
    g.only_call("c5", "Sources/App/Retro.swift:R::z")
        .expect_qualified();
    g.only_call("c6", "Sources/App/Classes.swift:Base::make")
        .expect_qualified();
}

#[test]
fn rit_a_call_through_a_module_qualified_conformances_extension() {
    let g = through_supertypes();
    g.only_call("c7", "Sources/App/Kit+Run.swift:Runner::run")
        .expect_qualified();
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

#[test]
fn rit_a_call_through_a_qualified_conformance_never_reaches_the_qualifiers_namespace() {
    let g = qualified_conformance();
    assert!(g
        .calls_into("classNsCaller", "Sources/App/ClassKit.swift:")
        .is_empty());
}

#[test]
fn rit_a_call_through_a_qualified_entry_never_reaches_the_qualifiers_class_or_extension() {
    let g = qualified_conformance();
    assert!(g
        .calls_into("extNsCaller", "Sources/App/Ext+Runner.swift:")
        .is_empty());
    assert!(g
        .calls_into("classOnClassCaller", "Sources/App/ClassKit.swift:")
        .is_empty());
    assert!(g
        .calls_into("protoParentCaller", "Sources/App/ClassKit.swift:")
        .is_empty());
}

#[test]
fn rit_a_call_through_a_superclass_entry_or_a_raw_type() {
    let g = qualified_conformance();
    g.only_call(
        "classConstraintCaller",
        "Sources/App/Plain.swift:Plain::plainFoo",
    )
    .expect_qualified();
    g.only_call("enumBaseCaller", "Sources/App/Bases.swift:EnumBase::make")
        .expect_qualified();
    g.only_call(
        "protoBaseCaller",
        "Sources/App/Bases.swift:ProtoBase::build",
    )
    .expect_qualified();
    // `String` is K's raw-value type, not a supertype, so String's extension is not walked.
    assert!(g
        .calls_into("rawCaller", "Sources/App/String+RawX.swift:")
        .is_empty());
}

#[test]
fn rit_a_call_sees_only_the_modules_its_file_can_see() {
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
}

#[test]
fn rit_a_call_sees_the_modules_an_import_re_exports() {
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
}

#[test]
fn rit_a_copy_in_no_module_wins_only_where_it_wins_with_every_copy_kept() {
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
}

fn module_qualified() -> Graph {
    Graph::index(&[
        ("Sources/A/SHA256.swift", "import Foundation\npublic enum SHA256 { public static func hash(data: Data) -> Int { 0 } }\n"),
        ("Sources/B/UseQualified.swift", "import Foundation\nimport CryptoKit\nfunc digestQualified(d: Data) { _ = CryptoKit.SHA256.hash(data: d) }\n"),
    ])
}

/// Fork wrong (its `it.fails`): the type-path resolver does not apply the module rule, so the SDK call reaches A's
/// SHA256. This pins the fork's answer.
#[test]
fn rit_a_module_qualified_call_reaches_a_project_type_fork_answer() {
    assert_eq!(
        module_qualified().calls_into("digestQualified", "Sources/A/"),
        ["Sources/A/SHA256.swift:SHA256::hash"]
    );
}

#[test]
#[ignore = "fork wrong: `CryptoKit.SHA256.hash` names the SDK's type (the file imports CryptoKit, not A), so no edge"]
fn rit_a_module_qualified_call_reaches_a_project_type_correct_answer() {
    assert!(module_qualified()
        .calls_into("digestQualified", "Sources/A/")
        .is_empty());
}
