//! Resolve's outside-type receiver gate over the whole extractor and resolver (`Graph`): a call written on a
//! receiver the project does not declare as a type stays closed in Rust, unless a project node of a type kind carries
//! the receiver's name (fork `matchMethodCall` `typesOnly`, name-matcher.ts:25211-25220); Swift keeps it open on any
//! namesake. Four cases, each an integration test: extract's Rust and Swift extractors make the nodes and
//! references, and resolve's name matcher binds them.

use crate::support::e2e::Graph;

const MANIFEST: &str = "[package]\nname = \"app\"\nversion = \"0.1.0\"\n";

/// The references out of the functions named `caller` that nothing resolved, by name.
fn unresolved(g: &Graph, caller: &str) -> Vec<String> {
    let ids: Vec<_> = g.nodes().iter().filter(|n| n.name == caller).map(|n| n.id.clone()).collect();
    g.failed().iter().filter(|r| ids.contains(&r.from_node_id)).map(|r| r.reference_name.clone()).collect()
}

pub(crate) const CASES: &[crate::Case] = &[
    // Case 1: `Uuid` is the outside crate's (`use uuid::Uuid;`); the project's only `Uuid` is an enum member, which is
    // not a type kind, so `Uuid::parse_str` stays closed and does not reach the project's `BridgeConfig::parse_str`.
    ("rit_rust_outside_type_beside_an_enum_member_namesake_gets_no_edge", || {
        let src = "use uuid::Uuid;\nenum IdKind {\n    Uuid,\n    Seq,\n}\nstruct BridgeConfig;\nimpl BridgeConfig {\n    pub fn parse_str(s: &str) -> Self {\n        BridgeConfig\n    }\n}\nfn load() {\n    let _ = Uuid::parse_str(\"x\");\n}\n";
        let g = Graph::index(&[("Cargo.toml", MANIFEST), ("src/lib.rs", src)]);
        assert_eq!(g.call_targets("src/lib.rs", "load"), Vec::<String>::new(), "unresolved {:?}", unresolved(&g, "load"));
        assert_eq!(unresolved(&g, "load"), ["Uuid::parse_str"], "the call is refused, not missing");
    }),
    // Case 2: the project's only `Client` is a function, not a type kind, so `Client::connect()` does not reach the
    // project's `McpStdioClient::connect`.
    ("rit_rust_outside_type_beside_a_function_namesake_gets_no_edge", || {
        let src = "pub fn Client() {}\npub struct McpStdioClient;\nimpl McpStdioClient {\n    pub fn connect() -> Self {\n        McpStdioClient\n    }\n}\nfn start() {\n    let _ = Client::connect();\n}\n";
        let g = Graph::index(&[("Cargo.toml", MANIFEST), ("src/lib.rs", src)]);
        assert_eq!(g.call_targets("src/lib.rs", "start"), Vec::<String>::new(), "unresolved {:?}", unresolved(&g, "start"));
        assert_eq!(unresolved(&g, "start"), ["Client::connect"], "the call is refused, not missing");
    }),
    // Case 3: the project declares `struct Uuid` with `new_v4`; a struct is a type kind, so `Uuid::new_v4()` stays
    // open and binds to the project's own method.
    ("rit_rust_project_struct_receiver_keeps_its_edge", || {
        let src = "pub struct Uuid {}\nimpl Uuid {\n    pub fn new_v4() -> Self {\n        Uuid {}\n    }\n}\nfn make() {\n    let _ = Uuid::new_v4();\n}\n";
        let g = Graph::index(&[("Cargo.toml", MANIFEST), ("src/lib.rs", src)]);
        assert_eq!(g.call_targets("src/lib.rs", "make"), ["Uuid::new_v4"], "unresolved {:?}", unresolved(&g, "make"));
    }),
    // Case 4: Swift has no type-kind gate; an enum case named `Uuid` keeps `Uuid.parse_str` open, so the call keeps its
    // edge to the project's `BridgeConfig.parse_str`, as the fork does.
    ("rit_swift_enum_case_namesake_keeps_the_call_open", || {
        let src = "enum IdKind {\n    case Uuid\n    case Seq\n}\nstruct BridgeConfig {\n    static func parse_str(_ s: String) -> BridgeConfig {\n        return BridgeConfig()\n    }\n}\nfunc load() {\n    _ = Uuid.parse_str(\"x\")\n}\n";
        let g = Graph::index(&[("Sources/App/Load.swift", src)]);
        assert_eq!(g.call_targets("Sources/App/Load.swift", "load"), ["BridgeConfig::parse_str"], "unresolved {:?}", unresolved(&g, "load"));
    }),
];
