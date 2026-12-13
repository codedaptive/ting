use super::*;

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_overloads_in_a_type_and_its_extensions", || {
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
    }),
    ("rit_a_type_member_that_is_not_a_method", || {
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
    }),
    ("rit_a_call_through_a_types_supertypes", || {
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
    }),
    ("rit_a_call_through_a_module_qualified_conformances_extension", || {
        let g = through_supertypes();
        g.only_call("c7", "Sources/App/Kit+Run.swift:Runner::run")
            .expect_qualified();
    }),
    ("rit_a_call_through_a_qualified_conformance_never_reaches_the_qualifiers_namespace", || {
        let g = qualified_conformance();
        assert!(g
            .calls_into("classNsCaller", "Sources/App/ClassKit.swift:")
            .is_empty());
    }),
    ("rit_a_call_through_a_qualified_entry_never_reaches_the_qualifiers_class_or_extension", || {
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
    }),
    ("rit_a_call_through_a_superclass_entry_or_a_raw_type", || {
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
    }),
];
