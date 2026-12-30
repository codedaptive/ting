// codechi:test rit
//! Fork rust-receiver-chains.test.ts (f2b04c92, #2836): a Rust call keeps the receiver chain it is written on, and the
//! resolver reads the receiver's type through the whole chain. Ported: the `issue` workspace (lines 44-77 of the fork),
//! the `chains` crate (79-124), and the cold half of the parked-until-sync case (253-271).
//!
//! Not ported, each for its reason:
//! - fork 'Rust call references keep their receiver chain' (190-245, the `extractFromSource` cases at 218, 227 and 234):
//!   extraction-only, extraction's (they read the unresolved `calls` names, not any resolver result);
//! - fork 253's sync half (273-279: the file edit and `cg.sync()` that resolves the parked call): sync, not resolution.
//!
//! The fork's `callsAt(name, file, line)` with its `refName` is `Graph::calls_on_line_with_ref`.

use crate::support::e2e::Graph;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

const ISSUE: &[(&str, &str)] = &[
    (
        "Cargo.toml",
        "[workspace]\nmembers = [\"api\", \"app\"]\nresolver = \"2\"\n",
    ),
    (
        "api/Cargo.toml",
        "[package]\nname = \"api\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\n",
    ),
    ("api/src/lib.rs", "pub trait Store {\n    fn put(&self, key: &str);\n}\n"),
    (
        "app/Cargo.toml",
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\napi = { path = \"../api\" }\n",
    ),
    (
        "app/src/lib.rs",
        r#"use api::Store;

pub struct Services { pub store: Box<dyn Store> }
pub struct Svc { pub services: Services, pub store: Box<dyn Store> }

impl Svc {
    pub fn a(&self) { self.services.store.put("a"); }
    pub fn b(&self) { let _ = self.services.store.put("b"); }
    pub fn c(&self) {
        self
            .services
            .store
            .put("c");
    }
    pub fn d(&self) { self.store.put("d"); }
    pub fn e(&self) {
        self
            .store
            .put("e");
    }
    pub fn m(&self) { self.store().put("m"); }
    pub fn store(&self) -> &dyn Store { &*self.store }
}
"#,
    ),
];

const CHAINS: &[(&str, &str)] = &[
    (
        "Cargo.toml",
        "[package]\nname = \"chains\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\n",
    ),
    (
        "src/lib.rs",
        r#"pub struct Row { cells: Vec<u8> }

impl Row {
    pub fn get(&self, i: usize) -> u8 { self.cells[i] }
}

pub struct Table { rows: Vec<Row>, names: Vec<String> }

impl Table {
    pub fn get(&self, _k: &str) -> &Row { &self.rows[0] }
    pub fn names(&self) -> &Vec<String> { &self.names }
}

pub struct Db { pub table: Table }
pub struct Wrap(pub Table);

/// A project namesake of std's `len`.
pub struct Counter;

impl Counter {
    pub fn len(&self) -> usize { 0 }
}

impl Db {
    pub fn cell(&self) -> u8 { self.table.get("a").get(0) }
    pub fn count(&self) -> usize { self.table.names().len() }
}

impl Wrap {
    pub fn first(&self) -> u8 { self.0.get("c").get(2) }
}

pub fn local(db: &Db) -> u8 {
    db.table
        .get("b")
        .get(1)
}
"#,
    ),
];

const COLD: &[(&str, &str)] = &[
    (
        "Cargo.toml",
        "[package]\nname = \"later\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\n",
    ),
    (
        "src/lib.rs",
        r#"pub mod disk;

pub struct Services { pub disk: disk::Disk }
pub struct Svc { pub services: Services }

impl Svc {
    pub fn save(&self) { self.services.disk.flush(); }
}
"#,
    ),
    ("src/disk.rs", "pub struct Disk;\n"),
];

#[test]
fn rit_a_call_on_two_fields_keeps_its_receiver_on_one_line_after_let_and_split_by_rustfmt() {
    // fork :146-150: `self.services.store.put("a")` (line 7), `let _ = …put("b")` (8), the split chain (10).
    let g = Graph::index(ISSUE);
    for line in [7, 8, 10] {
        assert_eq!(
            g.calls_on_line_with_ref("app/src/lib.rs", line),
            ["Store::put instance-method self.services.store.put"],
            "line {line}"
        );
    }
}

#[test]
fn rit_a_call_on_a_method_calls_value_keeps_the_path_up_to_that_call_and_reaches_what_it_returns() {
    // fork :152-157: `self.store().put("m")` (line 21): the `put` on the value `store()` returns, and `store()` itself.
    let g = Graph::index(ISSUE);
    assert_eq!(
        g.calls_on_line_with_ref("app/src/lib.rs", 21),
        [
            "Store::put instance-method self.store().put",
            "Svc::store qualified-name self.store",
        ]
    );
}

#[test]
fn rit_a_call_on_one_field_keeps_what_it_had() {
    // fork :159-162: `self.store.put("d")` (15) and the split `self … .store … .put("e")` chain (17).
    let g = Graph::index(ISSUE);
    for line in [15, 17] {
        assert_eq!(
            g.calls_on_line_with_ref("app/src/lib.rs", line),
            ["Store::put instance-method self.store.put"],
            "line {line}"
        );
    }
}

#[test]
fn rit_leaves_no_call_unresolved() {
    // fork :164-166: every `calls` reference the resolver was given in `app/src/lib.rs` resolved.
    let g = Graph::index(ISSUE);
    let parked: Vec<&str> = g
        .failed()
        .iter()
        .filter(|r| r.file_path == "app/src/lib.rs")
        .filter(|r| matches!(r.reference_kind, ReferenceKind::Edge(EdgeKind::Calls)))
        .map(|r| r.reference_name.as_str())
        .collect();
    assert_eq!(parked, Vec::<&str>::new());
}

#[test]
fn rit_a_later_link_calling_the_same_name_is_told_from_the_receiver_through_self_a_tuple_field_and_a_parameter(
) {
    // fork :169-183: each chain's first `get` is `Table::get` on the receiver; the second `get` is `Row::get` on its value.
    let g = Graph::index(CHAINS);
    assert_eq!(
        g.calls_on_line_with_ref("src/lib.rs", 25),
        [
            "Row::get instance-method self.table.get().get",
            "Table::get instance-method self.table.get",
        ]
    );
    assert_eq!(
        g.calls_on_line_with_ref("src/lib.rs", 30),
        [
            "Row::get instance-method self.0.get().get",
            "Table::get instance-method self.0.get",
        ]
    );
    assert_eq!(
        g.calls_on_line_with_ref("src/lib.rs", 34),
        [
            "Row::get instance-method db.table.get().get",
            "Table::get instance-method db.table.get",
        ]
    );
}

#[test]
fn rit_a_call_on_a_method_calls_std_value_is_no_project_method() {
    // fork :185-187: `self.table.names().len()` (line 26): `Counter::len` (the project namesake of std's `len`) is not
    // the target; the only call on the line is `Table::names`.
    let g = Graph::index(CHAINS);
    assert_eq!(
        g.calls_on_line_with_ref("src/lib.rs", 26),
        ["Table::names instance-method self.table.names"]
    );
}

#[test]
fn rit_cold_index_parks_a_chain_under_its_full_receiver_name_until_a_sync_adds_the_method() {
    // fork :253-271, the cold half only: `disk.rs` has no `flush`, so the `calls` reference stays unresolved under the
    // chain's name. The fork's sync half (the file edit, `cg.sync()`, 273-279) is sync's.
    let g = Graph::index(COLD);
    let parked: Vec<&str> = g
        .failed()
        .iter()
        .filter(|r| r.file_path == "src/lib.rs")
        .filter(|r| matches!(r.reference_kind, ReferenceKind::Edge(EdgeKind::Calls)))
        .map(|r| r.reference_name.as_str())
        .collect();
    assert_eq!(parked, ["self.services.disk.flush"]);
}
