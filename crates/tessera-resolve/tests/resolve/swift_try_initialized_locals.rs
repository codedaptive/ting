//! A Swift local initialized through `try`, `try!`, `try?` or `await`, or with a generic type's constructor, has that
//! type: a call on it is a method of the type constructed (fork `swift-try-initialized-locals.test.ts`). Every target
//! has a namesake declared before it on another type, and no local is named like its type, so neither a first-declared
//! nor a receiver-name guess can pass.

use std::sync::OnceLock;

use crate::support::e2e::Graph;

const DECOYS: &str = "final class Archive {
    func store(_ v: Int) {}
}
final class Reloader {
    func load() {}
}
final class Lookup {
    func value(forKey k: String) -> Int? { nil }
}
final class Outbox {
    func send() {}
}
";

const TYPES: &str = "final class Storage {
    init(path: String) throws {}
    func store(_ v: Int) {}
}
final class Loader {
    init() async {}
    func load() {}
}
enum Disk {
    final class Backend<T> {
        init(config: Int) throws {}
        func value(forKey k: String) throws -> T? { nil }
    }
}
final class Pool<T> {
    init(capacity: Int) {}
    func value(forKey k: String) -> T? { nil }
}
final class Connection {
    func send() {}
}
final class Vault {
    init() throws {}
    func write<T>(_ block: () -> T) -> T { block() }
    func freeze() -> Vault { self }
}
final class Note {
    func freeze() -> Note { self }
}
final class Builder {
    init(host: String) throws {}
    func connect() -> Connection { Connection() }
}
";

const SCREEN: &str = "final class Screen {
    func a() { let x = try! Storage(path: \"x\"); x.store(1) }
    func b() throws { let y = try Storage(path: \"y\"); y.store(2) }
    func c() { let z = try? Storage(path: \"z\"); z?.store(3) }
    func d() async { let w = await Loader(); w.load() }
    func e() async throws { let r = try await Loader(); r.load() }
    func f() throws { let v = try Disk.Backend<Int>(config: 1); _ = try v.value(forKey: \"k\") }
    func g() { let t = Pool<String>(capacity: 1); _ = t.value(forKey: \"k\") }
    func h() { let u = Archive(); u.store(4) }
    func i() throws {
        var conn: Connection? = nil
        conn = try Builder(host: \"i\")
            .connect()
        conn?.send()
    }
    func j() {
        let obj = try! Vault().write { Note() }
        _ = obj.freeze()
    }
}
";

fn project() -> &'static Graph {
    static G: OnceLock<Graph> = OnceLock::new();
    G.get_or_init(|| {
        Graph::index(&[
            ("Sources/App/Decoys.swift", DECOYS),
            ("Sources/App/Types.swift", TYPES),
            ("Sources/App/Screen.swift", SCREEN),
        ])
    })
}

/// The methods `caller` calls, constructions aside (the fork's `methods` helper).
fn methods(caller: &str) -> Vec<String> {
    let g = project();
    g.call_targets("Sources/App/Screen.swift", caller)
        .into_iter()
        .filter(|qn| {
            let name = qn.rsplit("::").next().unwrap_or(qn);
            g.named(name).contains(&format!("method {qn}"))
        })
        .collect()
}

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_a_try_or_await_initialized_local_has_the_type_constructed", || {
        assert_eq!(methods("a"), ["Storage::store"]);
        assert_eq!(methods("b"), ["Storage::store"]);
        assert_eq!(methods("c"), ["Storage::store"]);
        assert_eq!(methods("d"), ["Loader::load"]);
        assert_eq!(methods("e"), ["Loader::load"]);
    }),
    ("rit_a_generic_constructor_gives_its_type", || {
        assert_eq!(methods("f"), ["Disk::Backend::value"]);
        assert_eq!(methods("g"), ["Pool::value"]);
        assert_eq!(methods("h"), ["Archive::store"]);
    }),
    ("rit_an_assignment_going_on_into_a_chain_keeps_the_declared_type", || {
        assert_eq!(methods("i"), ["Builder::connect", "Connection::send"]);
    }),
    ("rit_a_member_after_the_call_makes_the_local_what_that_member_returns", || {
        let j = methods("j");
        assert!(j.contains(&"Vault::write".to_string()), "{j:?}");
        assert!(!j.contains(&"Vault::freeze".to_string()), "{j:?}");
    }),
];
