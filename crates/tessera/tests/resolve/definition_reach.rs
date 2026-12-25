// codechi:test zit
use std::collections::{BTreeMap, BTreeSet};

use crate::support::cold_index::ColdIndex;
use ::resolve::{definition_delta, definition_reach, pair_nodes, DefinitionChange};
use ::shared::Language;
use ::source_files::detect_language;

struct Row {
    name: &'static str,
    unknown: &'static [Language],
    moves: bool,
    old: &'static [(&'static str, &'static str)],
    new: &'static [(&'static str, &'static str)],
}

#[test]
fn zit_definition_reach_covers_cold_binding_changes() {
    const JS_EMPTY: &[(&str, &str)] = &[
        ("src/b.ts", "export function x() {}\n"),
        ("src/lib/a.ts", "export function x() {}\n"),
        (
            "src/use.ts",
            "import { x } from './index';\nexport function run() { x(); }\n",
        ),
        ("src/index.ts", "export {};\n"),
    ];
    const JS_STAR: &[(&str, &str)] = &[
        JS_EMPTY[0],
        JS_EMPTY[1],
        JS_EMPTY[2],
        ("src/index.ts", "export * from './lib/a';\n"),
    ];
    const CARGO: (&str, &str) = (
        "Cargo.toml",
        "[package]\nname = \"sample\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    let rows = [
        Row { moves: true, name: "rust body use at column 0", unknown: &[Language::Rust], old: &[CARGO, ("src/lib.rs", "mod a;\nmod b;\nmod c;\n"), ("src/c.rs", "pub struct Bar;\n"), ("src/a.rs", "pub fn run() {\n}\n"), ("src/b.rs", "use crate::a::Bar;\npub fn f(_: Bar) {}\n")], new: &[CARGO, ("src/lib.rs", "mod a;\nmod b;\nmod c;\n"), ("src/c.rs", "pub struct Bar;\n"), ("src/a.rs", "pub fn run() {\nuse crate::c::Bar;\n}\n"), ("src/b.rs", "use crate::a::Bar;\npub fn f(_: Bar) {}\n")] },
        Row { moves: true, name: "rust path mod changed", unknown: &[Language::Rust], old: &[CARGO, ("src/lib.rs", "#[path = \"impls/one.rs\"] mod c;\nmod b;\n"), ("src/b.rs", "pub fn run() { crate::c::f(); }\n"), ("src/impls/one.rs", "pub fn other() {}\n"), ("src/impls/two.rs", "pub fn f() {}\n")], new: &[CARGO, ("src/lib.rs", "#[path = \"impls/two.rs\"] mod c;\nmod b;\n"), ("src/b.rs", "pub fn run() { crate::c::f(); }\n"), ("src/impls/one.rs", "pub fn other() {}\n"), ("src/impls/two.rs", "pub fn f() {}\n")] },
        Row { moves: true, name: "rust impl inside body", unknown: &[Language::Rust], old: &[CARGO, ("src/t.rs", "pub trait Tr { fn tr_method(&self) -> u32 { 1 } }\n"), ("src/a.rs", "use crate::t::Tr;\npub struct Foo;\npub fn setup() {}\n"), ("src/b.rs", "use crate::a::Foo;\nuse crate::t::Tr;\npub fn run(f: Foo) -> u32 { f.tr_method() }\n"), ("src/lib.rs", "mod t;\nmod a;\nmod b;\n")], new: &[CARGO, ("src/t.rs", "pub trait Tr { fn tr_method(&self) -> u32 { 1 } }\n"), ("src/a.rs", "use crate::t::Tr;\npub struct Foo;\npub fn setup() { impl Tr for Foo {} }\n"), ("src/b.rs", "use crate::a::Foo;\nuse crate::t::Tr;\npub fn run(f: Foo) -> u32 { f.tr_method() }\n"), ("src/lib.rs", "mod t;\nmod a;\nmod b;\n")] },
        Row { moves: true, name: "rust impl owner change", unknown: &[Language::Rust], old: &[CARGO, ("src/lib.rs", "mod a;\nmod b;\n"), ("src/a.rs", "pub struct T;\npub struct U;\nimpl T { pub fn helper(&self) {} }\n"), ("src/b.rs", "use crate::a::T;\npub fn run(t: T) { t.helper(); }\n")], new: &[CARGO, ("src/lib.rs", "mod a;\nmod b;\n"), ("src/a.rs", "pub struct T;\npub struct U;\nimpl U { pub fn helper(&self) {} }\n"), ("src/b.rs", "use crate::a::T;\npub fn run(t: T) { t.helper(); }\n")] },
        Row { moves: true, name: "rust field type change", unknown: &[Language::Rust], old: &[CARGO, ("src/lib.rs", "mod a;\nmod b;\n"), ("src/a.rs", "pub struct T;\npub struct U;\nimpl T { pub fn helper(&self) {} }\nimpl U { pub fn helper(&self) {} }\npub struct S { pub f: T }\n"), ("src/b.rs", "use crate::a::S;\npub fn run(s: S) { s.f.helper(); }\n")], new: &[CARGO, ("src/lib.rs", "mod a;\nmod b;\n"), ("src/a.rs", "pub struct T;\npub struct U;\nimpl T { pub fn helper(&self) {} }\nimpl U { pub fn helper(&self) {} }\npub struct S { pub f: U }\n"), ("src/b.rs", "use crate::a::S;\npub fn run(s: S) { s.f.helper(); }\n")] },
        Row { moves: false, name: "rust body-only edit", unknown: &[], old: &[CARGO, ("src/lib.rs", "mod a;\nmod b;\n"), ("src/a.rs", "pub fn x() -> u32 { 1 }\n"), ("src/b.rs", "use crate::a::x;\npub fn run() { x(); }\n")], new: &[CARGO, ("src/lib.rs", "mod a;\nmod b;\n"), ("src/a.rs", "pub fn x() -> u32 {\n    let y = 2;\n    y - 1\n}\n"), ("src/b.rs", "use crate::a::x;\npub fn run() { x(); }\n")] },
        Row { moves: true, name: "rust method made pub", unknown: &[Language::Rust], old: &[CARGO, ("src/lib.rs", "mod a;\nmod b;\n"), ("src/a.rs", "pub struct T;\nimpl T { fn helper(&self) {} }\n"), ("src/b.rs", "pub fn run(t: &dyn std::any::Any) { t.helper(); }\n")], new: &[CARGO, ("src/lib.rs", "mod a;\nmod b;\n"), ("src/a.rs", "pub struct T;\nimpl T { pub fn helper(&self) {} }\n"), ("src/b.rs", "pub fn run(t: &dyn std::any::Any) { t.helper(); }\n")] },
        Row { moves: true, name: "rust pub fn made private", unknown: &[Language::Rust], old: &[CARGO, ("src/lib.rs", "mod a;\nmod b;\n"), ("src/b.rs", "use crate::a::x;\npub fn run() { x(); }\n"), ("src/a.rs", "pub fn x() {}\n")], new: &[CARGO, ("src/lib.rs", "mod a;\nmod b;\n"), ("src/b.rs", "use crate::a::x;\npub fn run() { x(); }\n"), ("src/a.rs", "fn x() {}\n")] },
        Row { moves: true, name: "js index", unknown: &[], old: &[("src/main.ts", "import { foo1 } from './foo';\nexport function run() { foo1(); }\n")], new: &[("src/main.ts", "import { foo1 } from './foo';\nexport function run() { foo1(); }\n"), ("src/foo/index.ts", "export function foo1() {}\n")] },
        Row { moves: true, name: "python init", unknown: &[], old: &[("app.py", "import pkg\nfrom pkg import helper\ndef run():\n    helper()\n")], new: &[("app.py", "import pkg\nfrom pkg import helper\ndef run():\n    helper()\n"), ("pkg/__init__.py", "def helper():\n    pass\n")] },
        Row { moves: true, name: "rust mod", unknown: &[Language::Rust], old: &[("Cargo.toml", "[package]\nname = \"sample\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"), ("src/lib.rs", "mod foo;\nuse crate::foo::Thing;\npub fn run() { Thing::new(); }\n")], new: &[("Cargo.toml", "[package]\nname = \"sample\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"), ("src/lib.rs", "mod foo;\nuse crate::foo::Thing;\npub fn run() { Thing::new(); }\n"), ("src/foo/mod.rs", "pub struct Thing;\nimpl Thing { pub fn new() -> Thing { Thing } }\n")] },
        Row { moves: true, name: "js plain file", unknown: &[], old: &[("src/main.ts", "import { baz } from './bar';\nexport function run() { baz(); }\n")], new: &[("src/main.ts", "import { baz } from './bar';\nexport function run() { baz(); }\n"), ("src/bar.ts", "export function baz() {}\n")] },
        Row { moves: true, name: "js barrel gains wildcard", unknown: &[], old: JS_EMPTY, new: JS_STAR },
        Row { moves: true, name: "js barrel loses wildcard", unknown: &[], old: JS_STAR, new: JS_EMPTY },
        Row { moves: true, name: "python init gains star", unknown: &[], old: &[("helpers.py", "def x():\n    pass\n"), ("pkg/a.py", "def x():\n    pass\n"), ("pkg/__init__.py", ""), ("app.py", "from pkg import x\ndef run():\n    x()\n")], new: &[("helpers.py", "def x():\n    pass\n"), ("pkg/a.py", "def x():\n    pass\n"), ("pkg/__init__.py", "from .a import *\n"), ("app.py", "from pkg import x\ndef run():\n    x()\n")] },
        Row { moves: true, name: "js barrel alias", unknown: &[], old: &[("src/index.ts", "export * from './a';\n"), ("src/use.ts", "import { x as y } from './index';\nexport function run() { y(); }\n"), ("src/a.ts", "export function other() {}\n")], new: &[("src/index.ts", "export * from './a';\n"), ("src/use.ts", "import { x as y } from './index';\nexport function run() { y(); }\n"), ("src/a.ts", "export function other() {}\nexport function x() {}\n")] },
        Row { moves: true, name: "js direct alias", unknown: &[], old: &[("src/use.ts", "import { x as y } from './a';\nexport function run() { y(); }\n"), ("src/a.ts", "export function other() {}\n")], new: &[("src/use.ts", "import { x as y } from './a';\nexport function run() { y(); }\n"), ("src/a.ts", "export function other() {}\nexport function x() {}\n")] },
        Row { moves: true, name: "python barrel alias", unknown: &[], old: &[("pkg/__init__.py", "from .a import *\n"), ("app.py", "from pkg import x as y\ndef run():\n    y()\n"), ("pkg/a.py", "def other():\n    pass\n")], new: &[("pkg/__init__.py", "from .a import *\n"), ("app.py", "from pkg import x as y\ndef run():\n    y()\n"), ("pkg/a.py", "def other():\n    pass\ndef x():\n    pass\n")] },
        Row { moves: true, name: "function becomes method", unknown: &[], old: &[("src/a.ts", "export function run() {}\n"), ("src/use.ts", "import { run } from './a';\nexport function call() { run(); }\n")], new: &[("src/a.ts", "export class R { run() {} }\n"), ("src/use.ts", "import { run } from './a';\nexport function call() { run(); }\n")] },
        Row { moves: true, name: "overload count", unknown: &[], old: &[("A.kt", "class A {\n    fun f(x: Int) {}\n    fun f(x: String) {}\n}\n"), ("Use.kt", "class Use {\n    fun run(a: A) {\n        a.f()\n    }\n}\n")], new: &[("A.kt", "class A {\n    fun f(x: Int) {}\n    fun f(x: String) {}\n    fun f() {}\n}\n"), ("Use.kt", "class Use {\n    fun run(a: A) {\n        a.f()\n    }\n}\n")] },
        Row { moves: true, name: "paired definition moves a line", unknown: &[], old: &[("src/a.ts", "export function x() {}"), ("src/use.ts", "import { x } from './a';\nexport function run() { x(); }")], new: &[("src/a.ts", "\n\nexport function x() {}"), ("src/use.ts", "import { x } from './a';\nexport function run() { x(); }")] },
        Row { moves: true, name: "js added barrel", unknown: &[], old: &[("src/a.ts", "export function x() {}"), ("src/use.ts", "import { x } from './index';\nexport function run() { x(); }\n")], new: &[("src/a.ts", "export function x() {}"), ("src/index.ts", "export * from './a';"), ("src/use.ts", "import { x } from './index';\nexport function run() { x(); }\n")] },
        Row { moves: true, name: "js removed barrel", unknown: &[], old: &[("src/a.ts", "export function x() {}"), ("src/index.ts", "export * from './a';"), ("src/use.ts", "import { x } from './index';\nexport function run() { x(); }\n")], new: &[("src/a.ts", "export function x() {}"), ("src/use.ts", "import { x } from './index';\nexport function run() { x(); }\n")] },
        Row { moves: true, name: "js alias through gained wildcard", unknown: &[], old: &[("src/a.ts", "export function x() {}"), ("src/index.ts", "export {};"), ("src/use.ts", "import { x as y } from './index';\nexport function run() { y(); }\n")], new: &[("src/a.ts", "export function x() {}"), ("src/index.ts", "export * from './a';"), ("src/use.ts", "import { x as y } from './index';\nexport function run() { y(); }\n")] },
        Row { moves: true, name: "rust glob gained", unknown: &[Language::Rust], old: &[("Cargo.toml", "[package]\nname = \"sample\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"), ("src/a.rs", "pub fn x() {}"), ("src/b.rs", "pub fn run() { crate::x(); }\n"), ("src/lib.rs", "mod a;\nmod b;\n")], new: &[("Cargo.toml", "[package]\nname = \"sample\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"), ("src/a.rs", "pub fn x() {}"), ("src/b.rs", "pub fn run() { crate::x(); }\n"), ("src/lib.rs", "mod a;\nmod b;\npub use crate::a::*;\n")] },
        Row {
            moves: true,
            name: "rust alias", unknown: &[Language::Rust],
            old: &[
                ("Cargo.toml", "[package]\nname = \"sample\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
                ("src/lib.rs", "mod a;\nuse crate::a::x as y;\npub fn run() { y(); }\n"),
                ("src/a.rs", "pub fn other() {}"),
            ],
            new: &[
                ("Cargo.toml", "[package]\nname = \"sample\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
                ("src/lib.rs", "mod a;\nuse crate::a::x as y;\npub fn run() { y(); }\n"),
                ("src/a.rs", "pub fn other() {}\npub fn x() {}\n"),
            ],
        },
        Row { moves: true, name: "python init loses star", unknown: &[], old: &[("helpers.py", "def x():\n    pass\n"), ("pkg/a.py", "def x():\n    pass\n"), ("pkg/__init__.py", "from .a import *\n"), ("app.py", "from pkg import x\ndef run():\n    x()\n")], new: &[("helpers.py", "def x():\n    pass\n"), ("pkg/a.py", "def x():\n    pass\n"), ("pkg/__init__.py", ""), ("app.py", "from pkg import x\ndef run():\n    x()\n")] },
        Row { moves: true, name: "rust private alias in child", unknown: &[Language::Rust], old: &[("Cargo.toml", "[package]\nname = \"sample\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"), ("src/lib.rs", "mod a;\n"), ("src/a.rs", "mod c;\nfn other() {}\n"), ("src/a/c.rs", "use super::x as y;\npub fn run() { y(); }\n")], new: &[("Cargo.toml", "[package]\nname = \"sample\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"), ("src/lib.rs", "mod a;\n"), ("src/a.rs", "mod c;\nfn other() {}\nfn x() {}\n"), ("src/a/c.rs", "use super::x as y;\npub fn run() { y(); }\n")] },
        Row { moves: true, name: "js alias of added source", unknown: &[], old: &[("src/use.ts", "import { x as y } from './x';\nexport function run() { y(); }\n")], new: &[("src/use.ts", "import { x as y } from './x';\nexport function run() { y(); }\n"), ("src/x.ts", "export function x() {}\n")] },
        Row { moves: true, name: "python direct alias", unknown: &[], old: &[("app.py", "from a import x as y\ndef run():\n    y()\n"), ("a.py", "def other():\n    pass\n")], new: &[("app.py", "from a import x as y\ndef run():\n    y()\n"), ("a.py", "def other():\n    pass\ndef x():\n    pass\n")] },
    ];
    let mut failures = Vec::new();
    for row in rows {
        let result = std::panic::catch_unwind(|| check_row(&row));
        if result.is_err() {
            failures.push(row.name);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

fn check_row(row: &Row) {
    let old_files: BTreeMap<_, _> = row.old.iter().copied().collect();
    let new_files: BTreeMap<_, _> = row.new.iter().copied().collect();
    let old = ColdIndex::with_source(row.old, &[], 1, 10_000, None);
    let new = ColdIndex::with_source(row.new, &[], 1, 10_000, None);
    let paths: BTreeSet<_> = old_files.keys().chain(new_files.keys()).copied().collect();
    let changes: Vec<_> = paths
        .iter()
        .filter(|p| old_files.get(*p) != new_files.get(*p))
        .map(|path| DefinitionChange {
            path: (*path).to_string(),
            before: old
                .nodes
                .iter()
                .filter(|n| n.file_path == *path)
                .cloned()
                .collect(),
            after: new
                .nodes
                .iter()
                .filter(|n| n.file_path == *path)
                .cloned()
                .collect(),
            before_text: old_files.get(path).map(|text| (*text).to_string()),
        })
        .collect();
    let delta = definition_delta(&changes);
    let reach = definition_reach(&new.sync_context(&old, &changes), &changes);
    let bound_names: BTreeSet<_> = delta.union(&reach.target_names).cloned().collect();
    let parked_keys: BTreeSet<_> = delta.union(&reach.parked_keys).cloned().collect();
    let old_pairs: BTreeSet<_> = old.nodes.iter().map(|n| (&n.file_path, &n.name)).collect();
    let new_pairs: BTreeSet<_> = new.nodes.iter().map(|n| (&n.file_path, &n.name)).collect();
    let set_delta: BTreeSet<_> = old_pairs
        .symmetric_difference(&new_pairs)
        .map(|(_, name)| (*name).clone())
        .collect();
    let paired_name = match row.name {
        "function becomes method" => Some("run"),
        "overload count" => Some("f"),
        _ => None,
    };
    if let Some(name) = paired_name {
        assert!(
            !set_delta.contains(name),
            "{}: set-only delta unexpectedly includes {name}",
            row.name
        );
        assert!(
            delta.contains(name),
            "{}: unpaired {name} missing from delta",
            row.name
        );
    }
    let mut moved = 0;
    let old_outcomes = old.outcomes();
    let new_outcomes = new.outcomes();
    for (key, before) in &old_outcomes {
        if old_files.get(key.0.as_str()) != new_files.get(key.0.as_str()) {
            continue;
        }
        let after = new_outcomes.get(key).unwrap_or_else(|| {
            panic!(
                "{}: missing unchanged reference {key:?} in new cold index",
                row.name
            )
        });
        if before == after {
            continue;
        }
        moved += 1;
        let language = detect_language(&key.0, old_files.get(key.0.as_str()).copied(), None, None);
        if reach.unknown.contains(&language) || row.unknown.contains(&language) {
            continue;
        }
        if before.targets.is_empty() {
            assert!(
                !before.parked.is_disjoint(&parked_keys),
                "{}: parked {key:?}: {:?}, delta={delta:?}, reach={reach:?}",
                row.name,
                before.parked
            );
        } else {
            for (id, name) in &before.targets {
                if let Some(new_id) = changes
                    .iter()
                    .find_map(|change| pair_nodes(&change.before, &change.after).remove(id))
                {
                    assert!(
                        new.nodes
                            .iter()
                            .any(|node| node.id == new_id && node.name == *name),
                        "{}: paired target {new_id} missing or not named {name}",
                        row.name
                    );
                    if after.targets.contains(&(new_id, name.clone())) {
                        continue;
                    }
                }
                assert!(
                    bound_names.contains(name),
                    "{}: bound {key:?} to {name}: delta={delta:?}, reach={reach:?}",
                    row.name
                );
            }
        }
    }
    if row.moves {
        assert!(
            moved > 0,
            "{}: no moved references: old={old_outcomes:?}, new={new_outcomes:?}",
            row.name
        );
    } else {
        assert_eq!(moved, 0, "{}: unexpected moved references", row.name);
    }
    assert_eq!(
        reach.unknown,
        row.unknown.iter().copied().collect(),
        "{}: unexpected unknown languages",
        row.name
    );
}
