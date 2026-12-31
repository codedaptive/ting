// codechi:test zit
//! Fork rust-loop-tuple-field-types.test.ts (f2b04c92): a Rust `for` loop's variable is an item of what the loop iterates
//! (a field's `Vec<Item>`, a map's `(K, V)`, `.enumerate()`'s `(usize, T)`, a method's `impl Iterator<Item = T>`), and a
//! name a tuple pattern binds is the tuple's field at its place, so a call on either reaches that type's method, not a
//! same-named method of another type. Fixtures as in the fork's `beforeAll` (the `oneshot` module is written twice,
//! as the fork writes it). The fork's `callsFrom` is `Graph::calls_at`. All nine fork cases (170-214) are ported.

use crate::support::e2e::Graph;

/// Two modules of one shape: tokio's `sync::oneshot` and the loom tests' `loom_oneshot`.
const ONESHOT: &str = r#"pub struct Sender;

impl Sender {
    pub fn send(&self) {}
}

pub struct Receiver;

impl Receiver {
    pub fn recv(&self) {}
}

pub fn channel() -> (Sender, Receiver) {
    (Sender, Receiver)
}
"#;

const MODEL: &str = r#"pub struct Item;

impl Item {
    pub fn price(&self) -> u32 {
        0
    }
}

pub struct Key;

impl Key {
    pub fn label(&self) {}
}

// Same-file namesakes, which a guess by name alone may take.
pub struct Decoy;

impl Decoy {
    pub fn price(&self) -> u32 {
        0
    }
    pub fn label(&self) {}
}

pub struct Store {
    pub items: Vec<Item>,
    pub index: std::collections::HashMap<Key, Item>,
    pub pair: (Key, Item),
}

impl Store {
    pub fn all(&self) -> impl Iterator<Item = &Item> {
        self.items.iter()
    }
    pub fn total(&self) -> u32 {
        let mut sum = 0;
        for item in &self.items {
            sum += item.price();
        }
        sum
    }
    pub fn entries(&self) {
        for (key, item) in &self.index {
            key.label();
            item.price();
        }
    }
    pub fn numbered(&self) {
        for (i, item) in self.items.iter().enumerate() {
            item.price();
        }
    }
    pub fn keys(&self) {
        for key in self.index.keys() {
            key.label();
        }
    }
    pub fn walk(&self) {
        for item in self.all() {
            item.price();
        }
    }
    pub fn split(&self) {
        let (key, item) = &self.pair;
        key.label();
        item.price();
    }
}

fn make_pair() -> (Key, Item) {
    (Key, Item)
}

pub fn unpack() {
    let (key, item) = make_pair();
    key.label();
    item.price();
}

pub fn shadowed(store: Store, item: Decoy) {
    item.label();
    for item in store.index.values() {
        item.price();
    }
}
"#;

const FILES: &[(&str, &str)] = &[
    (
        "Cargo.toml",
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\n",
    ),
    (
        "src/main.rs",
        "mod loom;\nmod model;\nmod oneshot;\nmod loom_oneshot;\n\nfn main() {}\n",
    ),
    ("src/oneshot.rs", ONESHOT),
    ("src/loom_oneshot.rs", ONESHOT),
    (
        "src/loom.rs",
        r#"use crate::loom_oneshot as oneshot;

pub fn run() {
    let (tx, rx) = oneshot::channel();
    tx.send();
    rx.recv();
}
"#,
    ),
    ("src/model.rs", MODEL),
];

#[test]
fn rit_a_for_loop_variable_is_an_item_of_the_field_the_loop_iterates() {
    // fork :170-172: `for item in &self.items` (`Vec<Item>`), `item.price()` (`Item::price`, model.rs:4).
    let g = Graph::index(FILES);
    assert_eq!(g.calls_at("src/model.rs", "total"), ["src/model.rs@4"]);
}

#[test]
fn rit_a_for_loop_tuple_pattern_is_a_maps_key_and_value() {
    // fork :174-176: `for (key, item) in &self.index`: `key.label()` (Key::label, 12), `item.price()` (4).
    let g = Graph::index(FILES);
    assert_eq!(
        g.calls_at("src/model.rs", "entries"),
        ["src/model.rs@12", "src/model.rs@4"]
    );
}

#[test]
fn rit_a_for_loop_variable_is_numbered_by_enumerate() {
    // fork :178-180: `for (i, item) in self.items.iter().enumerate()` gives `item: &Item`.
    let g = Graph::index(FILES);
    assert_eq!(g.calls_at("src/model.rs", "numbered"), ["src/model.rs@4"]);
}

#[test]
fn rit_a_for_loop_variable_is_a_maps_key_through_keys() {
    // fork :182-184: `for key in self.index.keys()` gives `key: &Key`, so `key.label()` is `Key::label` (12).
    let g = Graph::index(FILES);
    assert_eq!(g.calls_at("src/model.rs", "keys"), ["src/model.rs@12"]);
}

#[test]
fn rit_a_for_loop_variable_is_the_item_a_methods_impl_iterator_hands_out() {
    // fork :186-188: `for item in self.all()` where `all` returns `impl Iterator<Item = &Item>` (line 32).
    let g = Graph::index(FILES);
    assert_eq!(
        g.calls_at("src/model.rs", "walk"),
        ["src/model.rs@32", "src/model.rs@4"]
    );
}

#[test]
fn rit_a_for_loop_variable_hides_a_parameter_of_its_name_and_is_a_maps_value_through_values() {
    // fork :190-193: `item.label()` on the `Decoy` parameter (22), then `for item in store.index.values()` (`Item`, 4).
    let g = Graph::index(FILES);
    assert_eq!(
        g.calls_at("src/model.rs", "shadowed"),
        ["src/model.rs@22", "src/model.rs@4"]
    );
}

#[test]
fn rit_a_name_a_tuple_pattern_binds_is_the_field_of_a_tuple_typed_field_at_its_place() {
    // fork :196-199: `let (key, item) = &self.pair;` with `pair: (Key, Item)`.
    let g = Graph::index(FILES);
    assert_eq!(
        g.calls_at("src/model.rs", "split"),
        ["src/model.rs@12", "src/model.rs@4"]
    );
}

#[test]
fn rit_a_name_a_tuple_pattern_binds_is_the_field_of_the_tuple_a_use_as_alias_function_returns() {
    // fork :201-210: `oneshot::channel()` under `use crate::loom_oneshot as oneshot` is loom_oneshot's, so
    // `tx.send()` (loom_oneshot.rs:4) and `rx.recv()` (10) are its types', never oneshot.rs's.
    let g = Graph::index(FILES);
    let calls = g.calls_at("src/loom.rs", "run");
    assert!(
        calls.contains(&"src/loom_oneshot.rs@4".to_string()),
        "{calls:?}"
    );
    assert!(
        calls.contains(&"src/loom_oneshot.rs@10".to_string()),
        "{calls:?}"
    );
    assert!(
        !calls.contains(&"src/oneshot.rs@4".to_string()),
        "{calls:?}"
    );
    assert!(
        !calls.contains(&"src/oneshot.rs@10".to_string()),
        "{calls:?}"
    );
}

#[test]
fn rit_a_name_a_tuple_pattern_binds_is_the_field_of_a_functions_returned_tuple_at_its_place() {
    // fork :212-214: `let (key, item) = make_pair();` (make_pair returns `(Key, Item)`, line 70).
    let g = Graph::index(FILES);
    assert_eq!(
        g.calls_at("src/model.rs", "unpack"),
        ["src/model.rs@12", "src/model.rs@4", "src/model.rs@70"]
    );
}
