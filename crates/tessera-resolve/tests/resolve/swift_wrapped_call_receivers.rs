//! A Swift call through a prefix operator, `try` or `await` keeps its name and receiver (fork
//! `swift-wrapped-call-receivers.test.ts`).

use std::sync::OnceLock;

use ::shared_model::EdgeKind;

use crate::support::e2e::Graph;

const PARSER: &str = "final class Parser {
    static func make() -> Parser { Parser() }
    func parse(_ s: String) throws -> Int { 0 }
}
final class Lexer {
    func parse(_ s: String) throws -> Int { 1 }
}
final class Reader {
    func read(_ s: String) throws -> Int { 0 }
}
final class Tape {
    func read(_ s: String) throws -> Int { 1 }
}
final class Loader {
    static func shared() -> Loader { Loader() }
    func fetch(_ s: String) async throws -> Int { 0 }
}
final class Cache {
    func fetch(_ s: String) async throws -> Int { 1 }
}
";

const SCREEN: &str = "final class Screen {
    let store = Store()
    func isReady() -> Bool { true }
    func one() -> Bool { !isReady() }
    func two(_ id: Int) -> Bool { !store.contains(id) }
    func three() -> Bool { !Config.check() }
    func four() -> Int { -Config.offset() }
    func five() -> Bool { !Settings.Defaults.isOn() }
    func six(_ s: String) throws -> Int { try Parser.make().parse(s) }
    func seven(_ s: String) -> Int { try! Reader().read(s) }
    func eight(_ s: String) async throws -> Int { try await Loader.shared().fetch(s) }
    func nine() -> Bool { !(isReady()) }
}
";

fn project() -> &'static Graph {
    static G: OnceLock<Graph> = OnceLock::new();
    G.get_or_init(|| {
        Graph::index(&[
            ("Sources/App/Store.swift", "final class Store {\n    func contains(_ id: Int) -> Bool { false }\n}\nfinal class Bag {\n    func contains(_ id: Int) -> Bool { true }\n}\n"),
            ("Sources/App/Config.swift", "enum Config {\n    static func check() -> Bool { true }\n    static func offset() -> Int { 1 }\n}\nenum Audit {\n    static func check() -> Bool { false }\n    static func offset() -> Int { 2 }\n}\n"),
            ("Sources/App/Settings.swift", "enum Settings {\n    enum Defaults {\n        static func isOn() -> Bool { true }\n    }\n}\nenum Flags {\n    enum Defaults {\n        static func isOn() -> Bool { false }\n    }\n}\n"),
            ("Sources/App/Parser.swift", PARSER),
            ("Sources/App/Screen.swift", SCREEN),
        ])
    })
}

fn reached(caller: &str) -> Vec<String> {
    project()
        .reached(caller, &[EdgeKind::Calls, EdgeKind::Instantiates])
        .into_iter()
        .map(|t| t.rsplit_once(':').map_or(t.clone(), |(q, _)| q.to_string()))
        .collect()
}

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_a_prefix_operator_keeps_the_calls_name_and_type_receiver", || {
        // `!isReady()` was a call of `!isReady`.
        assert_eq!(reached("one"), ["Screen::isReady"]);
        assert_eq!(reached("three"), ["Config::check"]);
        assert_eq!(reached("four"), ["Config::offset"]);
        assert_eq!(reached("five"), ["Settings::Defaults::isOn"]);
        // A negated parenthesized call reaches the call inside.
        assert_eq!(reached("nine"), ["Screen::isReady"]);
    }),
    ("rit_a_wrapped_call_on_a_typed_receiver_or_a_chain_reaches_that_types_member", || {
        assert_eq!(reached("two"), ["Store::contains"]);
        assert_eq!(reached("six"), ["Parser::make", "Parser::parse"]);
        assert_eq!(reached("seven"), ["Reader", "Reader::read"]);
        assert_eq!(reached("eight"), ["Loader::fetch", "Loader::shared"]);
    }),
];
