//! Not ported: the sync halves ("keeps the reference through a sync", the two "across a sync" cases past their cold
//! index): they need sync. Their cold indexes are ported (`a_cold_index_*`).

use ::shared_model::EdgeKind;

use crate::support::e2e::Graph;

const R: &[EdgeKind] = &[EdgeKind::References];
const C: &[EdgeKind] = &[EdgeKind::Calls];

const OWN: &str = "struct Helper { static func help() -> Int { 1 } }
class BaseCmd { class func launch() {} }
final class SubCmd: BaseCmd {}
protocol Runner {}
extension Runner { static func go() {} }
struct Job: Runner {}
struct Ext {}
extension Ext { static func make() {} }
enum E: Error { case bad(Int) }
extension JSONDecoder { func x() {} }
enum Outer { struct Inner {} }
";

const MIGRATOR: &str = "import Foundation
public enum EstateMigrator {
    /// Why a migration step refused or failed.
    public enum MigrationError: Error, CustomStringConvertible, Equatable {
        /// The source file is not a readable plaintext SQLite database.
        case sourceNotPlaintext(path: String)
        /// A sqlite3 call failed.
        case sqlite(step: String, detail: String)
        /// The install key file could not be created or read.
        case installKeyUnavailable(path: String, detail: String)
        public var description: String { \"migration\" }
    }
    public struct LoadedInstallKey { let bytes: [UInt8] }
    public static func encryptedEstate(in directory: URL) throws -> String? {
        let base = directory
        guard let stream = opendir(base.path) else {
            let code = errno
            if code == ENOENT { return nil }
            throw MigrationError.installKeyUnavailable(
                path: directory.path,
                detail: \"list the key directory: \\(code)\")
        }
        defer { closedir(stream) }
        return nil
    }
}
";

const MERKLE: &str = "struct MerklePrimitive {
    private enum PrimitiveError: Error, CustomStringConvertible {
        case message(String)
        var description: String { \"merkle\" }
    }
    func run() throws { throw PrimitiveError.message(\"bad root\") }
}
";

const RECEIVER: &str = "actor Receiver {
    private func restore(_ keys: [String]) async throws -> Int {
        var restored = 0
        for key in keys {
            if try await survive(key,
                                 limit: 1) { restored += 1 }
        }
        _ = try await store(key: 1,
            stamp: 2)
        return restored
    }
    private func survive(_ key: String, limit: Int) async throws -> Bool { true }
    private func store(key: Int, stamp: Int) async throws -> Int { 0 }
    nonisolated static func receivedFacts(_ x: Int) throws -> Int { x }
}
";

const WIRE_TESTS: &str = "@testable import Enc
@testable import Kit
private typealias P = WireProtocol
private typealias Mig = EstateMigrator
private typealias MigrationError = EstateMigrator.MigrationError
enum WireTests {
    static func request() { _ = P.Request(id: 1) }
    static func loaded() { _ = Mig.LoadedInstallKey(bytes: []) }
    static func thrown() throws { throw MigrationError.sqlite(step: \"open\", detail: \"x\") }
    static func external() { _ = P.decodeAll() }
}
";

const ENTRY: &str = "import App
import Kit
enum Entry {
    static func start() { MyTool.main() }
    static func args() { MyTool.main([\"a\"]) }
    static func pathed() { API.Tool.main() }
    static func own() -> Int { Helper.help() }
    static func inherited() { SubCmd.launch() }
    static func proto() { Job.go() }
    static func extended() { Ext.make() }
    static func enumCase() throws { throw E.bad(1) }
    static func sdk() { _ = JSONDecoder.default() }
    static func nested() { Inner.main() }
    static func fetch(db: Int) { _ = Todo.query(on: db) }
    static func received() throws -> Int { try Receiver.receivedFacts(1) }
}
";

fn shadowed() -> Graph {
    Graph::index(&[
        ("Sources/Kit/Config.swift", "struct Config {}\n"),
        ("Sources/Kit/Use.swift", "enum Use {\n    static func run() {\n        let Config = [1, 2]\n        _ = Config.withUnsafeBufferPointer { _ in 0 }\n    }\n}\n"),
    ])
}

const LIFE_TOOL: (&str, &str) = (
    "Sources/Life/LifeTool.swift",
    "import ArgumentParser\nstruct LifeTool: ParsableCommand {}\n",
);
const LIFE_CALLER: (&str, &str) = (
    "Sources/Life/Caller.swift",
    "enum Caller {\n    static func go() { LifeTool.external() }\n}\n",
);
const LIFE_EXT: (&str, &str) = (
    "Sources/Life/LifeExt.swift",
    "extension LifeTool { static func external() {} }\n",
);

fn life_state(g: &Graph) -> (Vec<String>, Vec<String>) {
    let both = &[EdgeKind::References, EdgeKind::Calls];
    let mut edges = g.edges_from("Caller::go", "LifeTool", both);
    edges.extend(g.edges_from("Caller::go", "external", both));
    edges.sort();
    (edges, g.failed_from("Caller::go", "LifeTool.external"))
}

const COMPLETE_JSON: (&str, &str) = ("Sources/Kit/CompleteJSON.swift", "enum CompleteJSON {\n    indirect enum Value { case object([Int]), array([Value]), boolean(Bool), null }\n    static func make() { _ = Value.boolean(true) }\n    static func first() { _ = Value.object([]) }\n}\n");

fn gaps() -> Graph {
    Graph::index(&[
        ("Sources/Kit/Fact.swift", "public struct KGFact { var operationalBitmap: Int64 = 0 }\n"),
        ("Sources/Kit/FactOperational.swift", "public extension KGFact {\n    static let recordedMask: Int64 = 1 << 17\n    static let perFieldMask: Int64 = 1 << 36\n    static let floorMask: Int64 = recordedMask\n        | perFieldMask\n    static func accessFloor(operational: Int64) -> Int64? { nil }\n}\n"),
        ("Sources/Kit/Uses.swift", "enum Uses {\n    static func floor() -> Int64? { KGFact.accessFloor(operational: 0) }\n}\n"),
    ])
}

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_references_the_project_type_keeps_the_call_unresolved_and_leaves_declared_members_alone", || {
        let g = Graph::index(&[
            (
                "Sources/Tool/MyTool.swift",
                "import ArgumentParser\nstruct MyTool: ParsableCommand { func run() throws {} }\n",
            ),
            (
                "Sources/Tool/API.swift",
                "enum API { struct Tool: ParsableCommand { func run() throws {} } }\n",
            ),
            ("Sources/Tool/Own.swift", OWN),
            (
                "Sources/App/Todo.swift",
                "import Fluent\nfinal class Todo: Model {}\n",
            ),
            ("Sources/Enc/EstateMigrator.swift", MIGRATOR),
            ("Sources/Enc/MerklePrimitive.swift", MERKLE),
            (
                "Sources/Kit/Wire.swift",
                "enum WireProtocol { struct Request { let id: Int } }\n",
            ),
            ("Tests/KitTests/WireTests.swift", WIRE_TESTS),
            ("Sources/Tool/Entry.swift", ENTRY),
        ]);
        let entry = |m: &str, target: &str, kinds: &[EdgeKind]| {
            g.edges_from(&format!("Entry::{m}"), target, kinds)
        };
        // 1. ArgumentParser's `main` on a ParsableCommand.
        assert_eq!(
            entry("start", "MyTool", &[]),
            ["references -> struct MyTool"]
        );
        assert_eq!(
            g.failed_from("Entry::start", "MyTool.main"),
            ["calls failed"]
        );
        // 2. With arguments.
        assert_eq!(entry("args", "MyTool", R), ["references -> struct MyTool"]);
        // 3. Through a type path, onto the nested type.
        assert_eq!(
            entry("pathed", "Tool", R),
            ["references -> struct API::Tool"]
        );
        // 4. Fluent's `query(on:)` on a Model: the edge, and the call stays unresolved.
        assert_eq!(entry("fetch", "Todo", R), ["references -> class Todo"]);
        assert_eq!(
            g.failed_from("Entry::fetch", "Todo.query"),
            ["calls failed"]
        );
        assert_eq!(entry("own", "help", C), ["calls -> method Helper::help"]);
        assert_eq!(entry("own", "Helper", R), ["references -> struct Helper"]);
        assert_eq!(entry("inherited", "SubCmd", R), ["references -> class SubCmd"]);
        assert_eq!(entry("proto", "Job", R), ["references -> struct Job"]);
        let ext: Vec<String> = entry("extended", "Ext", R)
            .into_iter()
            .filter(|s| s.contains("-> struct "))
            .collect();
        assert_eq!(ext, ["references -> struct Ext"]);
        assert_eq!(entry("enumCase", "E", R), ["references -> enum E"]);
        // 12. The project only extends JSONDecoder. 13. A nested type named bare.
        assert!(entry("sdk", "JSONDecoder", &[]).is_empty());
        assert!(entry("nested", "Inner", &[]).is_empty());
        assert_eq!(
            g.edges_from("EstateMigrator::encryptedEstate", "MigrationError", R),
            ["references -> enum EstateMigrator::MigrationError"]
        );
        assert_eq!(
            g.edges_from("MerklePrimitive::run", "PrimitiveError", R),
            ["references -> enum MerklePrimitive::PrimitiveError"]
        );
        assert!(g.edges_from("WireTests::request", "P", R).is_empty());
        assert!(g.edges_from("WireTests::loaded", "Mig", R).is_empty());
        assert!(g
            .edges_from("WireTests::thrown", "MigrationError", R)
            .is_empty());
        assert!(g.edges_from("WireTests::external", "P", R).is_empty());
    }),
    ("rit_a_backticked_case_is_declared_and_the_receiver_must_be_visible", || {
        let g = Graph::index(&[
            ("Sources/Kit/Predicate.swift", "public enum StoragePredicate {\n    case isNull(Int)\n    case `in`(Int, [Int])\n}\n"),
            ("Tests/KitTests/Aliases.swift", "private typealias W = CoreAINuExtractWorkerProtocol\nprivate struct M { static func x() {} }\n"),
            ("Sources/Lib/SVD.swift", "struct JacobiSVD {\n    func decompose() throws {\n        var W = [Float](repeating: 0, count: 4)\n        try W.withUnsafeMutableBufferPointer { _ in }\n        let M = [1, 2]\n        M.withUnsafeBufferPointer { _ in }\n    }\n}\n"),
            ("Sources/Tool/Tool.swift", "import ArgumentParser\nstruct Tool: ParsableCommand {\n    struct Inner { static func main() {} }\n    struct Second { static func main() {} }\n}\nstruct Cmd: ParsableCommand {}\nfunc helpMessage() -> String { \"\" }\n"),
            ("Sources/Tool/Gates.swift", "import Kit\nenum Gates {\n    static func backtick() { _ = StoragePredicate.in(1, []) }\n    static func outer() { Tool.main() }\n    static func help() -> String { Cmd.helpMessage() }\n}\n"),
        ]);
        assert_eq!(g.named("`in`"), ["enum_member StoragePredicate::`in`"]);
        assert_eq!(g.named("W"), ["type_alias W"]);
        assert_eq!(
            g.edges_from("Gates::backtick", "StoragePredicate", R),
            ["references -> enum StoragePredicate"]
        );
        // A local array named like another file's private alias or type.
        assert!(g.edges_from("JacobiSVD::decompose", "W", R).is_empty());
        assert!(g.edges_from("JacobiSVD::decompose", "M", R).is_empty());
        // `Inner.main` and `Second.main` are not `Tool.main`; ArgumentParser supplies Tool's.
        assert_eq!(
            g.edges_from("Gates::outer", "Tool", R),
            ["references -> struct Tool"]
        );
        assert!(g.edges_from("Gates::outer", "main", C).is_empty());
        assert_eq!(g.failed_from("Gates::outer", "Tool.main"), ["calls failed"]);
        // A top-level function beside a type is not its member.
        assert!(g.edges_from("Gates::help", "helpMessage", C).is_empty());
        assert_eq!(
            g.edges_from("Gates::help", "Cmd", R),
            ["references -> struct Cmd"]
        );
    }),
    // Fork wrong (its `it.fails`): Swift locals are not indexed, so a local shadowing a project type reads as the type.
    ("rit_a_local_that_shadows_a_project_type_fork_answer", || {
        assert_eq!(
            shadowed().edges_from("Use::run", "Config", R),
            ["references -> struct Config"]
        );
    }),
    ("rit_the_reference_needs_the_types_module_in_view", || {
        let g = Graph::index(&[
            ("Sources/A/SHA256.swift", "import Foundation\npublic enum SHA256 { public static func hash(data: Data) -> Int { 0 } }\n"),
            ("Sources/B/UseCrypto.swift", "import CryptoKit\nenum UseCrypto {\n    static func go() { _ = SHA256.other() }\n}\n"),
            ("Sources/C/UseA.swift", "import A\nenum UseA {\n    static func go() { _ = SHA256.other() }\n}\n"),
            ("Sources/Core/CoreType.swift", "public enum CoreType { public static func member() {} }\n"),
            ("Sources/Facade/Exports.swift", "@_exported import Core\n"),
            ("Sources/E/UseFacade.swift", "import Facade\nenum UseFacade {\n    static func go() { _ = CoreType.other() }\n}\n"),
        ]);
        assert_eq!(
            g.edges_from("UseA::go", "SHA256", R),
            ["references -> enum SHA256"]
        );
        assert!(g.edges_from("UseCrypto::go", "SHA256", R).is_empty());
        assert_eq!(
            g.edges_from("UseFacade::go", "CoreType", R),
            ["references -> enum CoreType"]
        );
    }),
    ("rit_a_cold_index_references_the_type_while_no_extension_declares_the_member", || {
        let (edges, rows) = life_state(&Graph::index(&[LIFE_TOOL, LIFE_CALLER]));
        assert_eq!(edges, ["references -> struct LifeTool"]);
        assert_eq!(rows, ["calls failed"]);
    }),
    ("rit_a_cold_index_calls_the_member_an_extension_declares", || {
        let (edges, rows) = life_state(&Graph::index(&[LIFE_TOOL, LIFE_CALLER, LIFE_EXT]));
        assert_eq!(
            edges,
            [
                "calls -> method LifeTool::external",
                "references -> struct LifeTool"
            ]
        );
        assert!(rows.is_empty());
    }),
    ("rit_the_first_case_of_a_comma_separated_list_is_declared", || {
        let g = Graph::index(&[COMPLETE_JSON]);
        assert_eq!(
            g.named("object"),
            ["enum_member CompleteJSON::Value::object"]
        );
        assert_eq!(
            g.edges_from("CompleteJSON::first", "Value", R),
            ["references -> enum CompleteJSON::Value"]
        );
    }),
];

pub(crate) const IGNORED: &[crate::Case] = &[
    // Ignored: "kernel: Receiver.swift has a parse error (the call split over two lines in `if try await`), and the kernel defers such a file to the wasm extractor, which this crate does not have"
    ("rit_a_member_the_grammar_indexes_under_a_method_is_declared", || {
        let g = Graph::index(&[
            ("Sources/Kit/Receiver.swift", RECEIVER),
            ("Sources/Tool/Entry.swift", "import Kit\nenum Entry {\n    static func received() throws -> Int { try Receiver.receivedFacts(1) }\n}\n"),
        ]);
        assert!(g.edges_from("Entry::received", "Receiver", R).is_empty());
    }),
    // Ignored: "fork wrong: `let Config = [1, 2]` shadows the type, so `Config.withUnsafeBufferPointer` references no project type"
    ("rit_a_local_that_shadows_a_project_type_correct_answer", || {
        assert!(shadowed().edges_from("Use::run", "Config", R).is_empty());
    }),
    // Ignored: "kernel: swift.rs indexes only the first case of a comma-separated `case a, b` list, so `Value.boolean` reads as an external member; the fork indexes every case"
    ("rit_every_case_of_a_comma_separated_list_is_declared", || {
        let g = Graph::index(&[COMPLETE_JSON]);
        for name in ["object", "array", "boolean", "null"] {
            assert_eq!(
                g.named(name),
                [format!("enum_member CompleteJSON::Value::{name}")]
            );
        }
        assert!(g.edges_from("CompleteJSON::make", "Value", R).is_empty());
    }),
    // The fork's `it.fails` (an extraction gap there: the `|` continuation ends the extension, so the member reads as
    // external). Not run here for another extraction gap of its own.
    // Ignored: "kernel: FactOperational.swift has a parse error and the kernel defers such a file to the wasm extractor, which this crate does not have"
    ("rit_a_member_of_an_extension_with_a_continued_line_is_declared", || {
        assert!(gaps().edges_from("Uses::floor", "KGFact", R).is_empty());
    }),
];
