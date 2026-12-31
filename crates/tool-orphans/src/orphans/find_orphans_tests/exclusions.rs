// codechi:test rit
use crate::orphans::find_orphans;
use super::super::fake_orphans_io_tests::FakeIo;
use super::super::fake_orphans_store_tests::{edge, file, node, FakeStore};
use tool_support::queries_shared::ChangeStatus;

#[test]
fn test_path_and_name_take_precedence_over_entry_and_count_once() {
    let store = FakeStore { nodes: vec![
        node("a", "main", "function", "tests/check.rs", 1, 1, "rust"),
        node("b", "testSomething", "function", "src/live.rs", 1, 1, "rust"),
        node("c", "main", "function", "src/main.rs", 1, 1, "rust"),
    ], ..Default::default() };
    let files = [file("tests/check.rs", ChangeStatus::Added, &[]), file("src/live.rs", ChangeStatus::Added, &[]), file("src/main.rs", ChangeStatus::Added, &[])];
    let report = find_orphans(&store, &files, &FakeIo::default()).unwrap();
    assert_eq!(report.added, 3); assert_eq!(report.excluded.test, 2); assert_eq!(report.excluded.entry, 1);
    assert_eq!(report.excluded.implementation, 0); assert_eq!(report.excluded.constructor, 0);
}

#[test]
fn rit_parser_excludes_rust_and_swift_test_attributes_not_comments() {
    let store = FakeStore { nodes: vec![
        node("a", "smoke", "function", "a.rs", 2, 2, "rust"),
        node("b", "live", "function", "a.rs", 4, 4, "rust"),
        node("c", "smokeSwift", "function", "a.swift", 1, 1, "swift"),
        node("d", "liveSwift", "function", "a.swift", 3, 3, "swift"),
    ], ..Default::default() };
    let mut io = FakeIo::default();
    io.sources.insert("a.rs".into(), "#[tokio::test]\nfn smoke() {}\n// #[test]\nfn live() {}\n".into());
    io.sources.insert("a.swift".into(), "@Test func smokeSwift() {}\n// @Test\nfunc liveSwift() {}\n".into());
    let report = find_orphans(&store, &[file("a.rs", ChangeStatus::Added, &[]), file("a.swift", ChangeStatus::Added, &[])], &io).unwrap();
    assert_eq!(report.excluded.test, 2);
    assert_eq!(report.orphans.iter().map(|e| e.name.as_str()).collect::<Vec<_>>(), ["live", "liveSwift"]);
}

#[test]
fn rit_nested_test_and_cfg_test_module_are_excluded() {
    let store = FakeStore { nodes: vec![
        node("t", "testOuter", "function", "a.rs", 1, 5, "rust"),
        node("h", "helper", "function", "a.rs", 3, 3, "rust"),
        node("m", "module_helper", "function", "a.rs", 8, 8, "rust"),
    ], ..Default::default() };
    let mut io = FakeIo::default();
    io.sources.insert("a.rs".into(), "fn testOuter() {\n\n fn helper() {}\n\n}\n#[cfg(test)]\nmod checks {\n fn module_helper() {}\n}\n".into());
    let report = find_orphans(&store, &[file("a.rs", ChangeStatus::Added, &[])], &io).unwrap();
    assert_eq!(report.excluded.test, 3); assert!(report.orphans.is_empty());
}

#[test]
fn runtime_entries_include_go_and_python_hooks_but_not_ordinary_dunders() {
    let store = FakeStore { nodes: vec![
        node("go", "init", "function", "x.go", 1, 1, "go"),
        node("len", "__len__", "method", "x.py", 1, 1, "python"),
        node("get", "__getattr__", "function", "x.py", 2, 2, "python"),
        node("dir", "__dir__", "function", "x.py", 3, 3, "python"),
        node("other", "__helper__", "function", "x.py", 4, 4, "python"),
    ], ..Default::default() };
    let report = find_orphans(&store, &[file("x.go", ChangeStatus::Added, &[]), file("x.py", ChangeStatus::Added, &[])], &FakeIo::default()).unwrap();
    assert_eq!(report.excluded.entry, 4);
    assert_eq!(report.orphans.iter().map(|e| e.name.as_str()).collect::<Vec<_>>(), ["__helper__"]);
}

#[test]
fn nested_runtime_names_are_not_entry_points() {
    let mut store = FakeStore { nodes: vec![
        node("go-parent", "outer", "function", "go.go", 1, 8, "go"),
        node("go-init", "init", "function", "go.go", 3, 3, "go"),
        node("py-parent", "Holder", "class", "py.py", 1, 8, "python"),
        node("py-get", "__getattr__", "function", "py.py", 3, 3, "python"),
        node("rs-parent", "outer", "function", "rust.rs", 1, 8, "rust"),
        node("rs-main", "main", "function", "rust.rs", 3, 3, "rust"),
    ], ..Default::default() };
    store.parents.insert("go-init".into(), vec!["go-parent".into()]);
    store.parents.insert("py-get".into(), vec!["py-parent".into()]);
    store.parents.insert("rs-main".into(), vec!["rs-parent".into()]);
    let files = [file("go.go", ChangeStatus::Modified, &[(3, 3)]), file("py.py", ChangeStatus::Modified, &[(3, 3)]), file("rust.rs", ChangeStatus::Modified, &[(3, 3)])];
    let report = find_orphans(&store, &files, &FakeIo::default()).unwrap();
    assert_eq!(report.excluded.entry, 0);
    assert_eq!(report.orphans.iter().map(|entry| entry.id.as_str()).collect::<Vec<_>>(), ["go-init", "py-get", "rs-main"]);
}

#[test]
fn rit_swift_main_type_and_its_main_are_entries() {
    let mut store = FakeStore { nodes: vec![node("app", "App", "struct", "app.swift", 1, 3, "swift"), node("main", "main", "method", "app.swift", 2, 2, "swift")], ..Default::default() };
    store.parents.insert("main".into(), vec!["app".into()]);
    let mut io = FakeIo::default(); io.sources.insert("app.swift".into(), "@main struct App {\n static func main() {}\n}\n".into());
    let report = find_orphans(&store, &[file("app.swift", ChangeStatus::Added, &[])], &io).unwrap();
    assert_eq!(report.excluded.entry, 2); assert!(report.orphans.is_empty());
}

#[test]
fn used_interface_requirement_and_constructor_of_used_type_are_excluded() {
    let mut store = FakeStore { nodes: vec![
        node("iface", "Shape", "interface", "a.ts", 1, 5, "typescript"),
        node("req", "area", "method", "a.ts", 2, 2, "typescript"),
        node("class", "Widget", "class", "a.ts", 7, 10, "typescript"),
        node("ctor", "constructor", "method", "a.ts", 8, 8, "typescript"),
    ], uses: vec![edge("driver", "iface", "b.ts", "a.ts", "references", 1, 1), edge("maker", "class", "b.ts", "a.ts", "references", 2, 2)], ..Default::default() };
    store.parents.insert("req".into(), vec!["iface".into()]); store.parents.insert("ctor".into(), vec!["class".into()]);
    let report = find_orphans(&store, &[file("a.ts", ChangeStatus::Added, &[])], &FakeIo::default()).unwrap();
    assert_eq!(report.excluded.implementation, 1); assert_eq!(report.excluded.constructor, 1);
    assert!(report.orphans.is_empty());
}

#[test]
fn indexed_conformance_follows_five_hops_but_not_six() {
    for (hops, excluded) in [(5, 1), (6, 0)] {
        let mut store = FakeStore { nodes: vec![node("class", "Thing", "class", "a.ts", 1, 10, "typescript"), node("method", "run", "method", "a.ts", 2, 2, "typescript")], ..Default::default() };
        store.parents.insert("method".into(), vec!["class".into()]);
        let mut previous = "class".to_string();
        for i in 1..=hops {
            let next = format!("base{i}");
            store.nodes.push(node(&next, &next, "interface", "base.ts", i, i, "typescript"));
            store.conformances.insert(previous, vec![next.clone()]); previous = next;
        }
        store.members.insert(previous, ["run".to_string()].into_iter().collect());
        let report = find_orphans(&store, &[file("a.ts", ChangeStatus::Modified, &[(2, 2)])], &FakeIo::default()).unwrap();
        assert_eq!(report.excluded.implementation, excluded, "{hops} hops");
    }
}

#[test]
fn external_requirements_exclude_listed_members_and_preserve_unlisted_bases() {
    for (base, member, excluded, external) in [("std::fmt::Display", "fmt", 1, None), ("constructor", "work", 0, Some("constructor")), ("toString", "work", 0, Some("toString"))] {
        let mut store = FakeStore { nodes: vec![node("class", "Thing", "struct", "a.rs", 1, 5, "rust"), node("method", member, "method", "a.rs", 2, 2, "rust")], ..Default::default() };
        store.parents.insert("method".into(), vec!["class".into()]); store.external.insert("class".into(), vec![base.into()]);
        let report = find_orphans(&store, &[file("a.rs", ChangeStatus::Modified, &[(2, 2)])], &FakeIo::default()).unwrap();
        assert_eq!(report.excluded.implementation, excluded);
        if let Some(name) = external { assert_eq!(report.orphans[0].external_conformances.as_deref(), Some(&[name.to_string()][..])); }
    }
}

#[test]
fn rit_swift_protocol_requirement_is_taken_from_parsed_body() {
    let mut store = FakeStore { nodes: vec![node("type", "Server", "struct", "a.swift", 1, 4, "swift"), node("method", "serve", "method", "a.swift", 2, 2, "swift"), node("protocol", "Serving", "interface", "p.swift", 1, 3, "swift")], ..Default::default() };
    store.parents.insert("method".into(), vec!["type".into()]); store.conformances.insert("type".into(), vec!["protocol".into()]);
    let mut io = FakeIo::default(); io.sources.insert("a.swift".into(), "struct Server {\n func serve() {}\n}\n".into()); io.sources.insert("p.swift".into(), "protocol Serving {\n func serve()\n}\n".into());
    let report = find_orphans(&store, &[file("a.swift", ChangeStatus::Modified, &[(2, 2)])], &io).unwrap();
    assert_eq!(report.excluded.implementation, 1);
}
