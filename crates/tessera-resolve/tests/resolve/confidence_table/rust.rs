//! Confidence of Rust path and scope resolutions through a real store.

use super::{check, edges_to, store_found, Row};
use crate::support::store_index::store_index;

pub(crate) const CASES: &[crate::Case] = &[
    ("zit_confidence_rust", || {
        let rows: &[Row] = &[
            Row {
                method: "Import", case: "crate-relative module path", value: 0.9, by: "import",
                fork: "IR:4003", rust: "r/driver/via_rust_path.rs:24",
                files: &[("Cargo.toml", "[package]\nname = \"app\"\n"), ("src/lib.rs", "pub mod util;\npub mod caller;\n"), ("src/util.rs", "pub fn take() {}\n"), ("src/caller.rs", "pub fn call() { crate::util::take(); }\n")],
                from: "src/caller.rs", target: "take", imports: false,
            },
            Row {
                method: "Import", case: "renamed use-bound function", value: 0.9, by: "import",
                fork: "NM:11078", rust: "r/rust/scope/match_rust_use_bound_name.rs:134",
                files: &[("Cargo.toml", "[package]\nname = \"app\"\n"), ("src/lib.rs", "pub mod util;\npub mod caller;\n"), ("src/util.rs", "pub fn take() {}\n"), ("src/caller.rs", "use crate::util::take as consume;\npub fn call() { consume(); }\n")],
                from: "src/caller.rs", target: "take", imports: false,
            },
            Row {
                method: "QN", case: "Self path to same-file method", value: 0.9, by: "qualified-name",
                fork: "NM:11794", rust: "r/rust/paths/match_rust_self_path.rs:58",
                files: &[("Cargo.toml", "[package]\nname = \"app\"\n"), ("src/lib.rs", "pub struct Error;\nimpl Error { pub fn new() -> Self { Error } pub fn make() -> Self { Self::new() } }\n")],
                from: "src/lib.rs", target: "Error::new", imports: false,
            },
            Row {
                method: "QN", case: "Self path to method in another file", value: 0.8, by: "qualified-name",
                fork: "NM:11794", rust: "r/rust/paths/match_rust_self_path.rs:51",
                files: &[("Cargo.toml", "[package]\nname = \"app\"\n"), ("src/lib.rs", "pub mod error;\npub mod make;\n"), ("src/error.rs", "pub struct Error;\nimpl Error { pub fn new() -> Self { Error } }\n"), ("src/make.rs", "use crate::error::Error;\nimpl Error { pub fn make() -> Self { Self::new() } }\n")],
                from: "src/make.rs", target: "Error::new", imports: false,
            },
            Row {
                method: "Import", case: "self-relative module path", value: 0.9, by: "import",
                fork: "IR:4003", rust: "r/driver/via_rust_path.rs:24",
                files: &[("Cargo.toml", "[package]\nname = \"app\"\n"), ("src/lib.rs", "pub mod util;\npub fn call() { self::util::take(); }\n"), ("src/util.rs", "pub fn take() {}\n")],
                from: "src/lib.rs", target: "take", imports: false,
            },
            Row {
                method: "Import", case: "super-relative module path", value: 0.9, by: "import",
                fork: "IR:4003", rust: "r/driver/via_rust_path.rs:24",
                files: &[("Cargo.toml", "[package]\nname = \"app\"\n"), ("src/lib.rs", "pub mod util;\npub mod caller;\n"), ("src/util.rs", "pub fn take() {}\n"), ("src/caller.rs", "pub fn call() { super::util::take(); }\n")],
                from: "src/caller.rs", target: "take", imports: false,
            },
            Row {
                method: "IM", case: "trait-provided method", value: 0.85, by: "instance-method",
                fork: "NM:13311", rust: "r/rust/calls/rust_provided_method.rs:44",
                files: &[("src/lib.rs", "pub trait Show { fn show(&self) {} }\npub struct Item;\nimpl Show for Item {}\npub fn call(item: Item) { item.show(); }\n")],
                from: "src/lib.rs", target: "Show::show", imports: false,
            },
            Row {
                method: "IM", case: "trait object method", value: 0.9, by: "instance-method",
                fork: "NM:13420", rust: "r/rust/calls/rust_traits_method_call.rs:44",
                files: &[("src/lib.rs", "pub trait Show { fn show(&self); }\npub fn call(item: &dyn Show) { item.show(); }\n")],
                from: "src/lib.rs", target: "Show::show", imports: false,
            },
            Row {
                method: "IM", case: "outside type project trait impl", value: 0.85, by: "instance-method",
                fork: "NM:13463", rust: "r/rust/calls/rust_outside_type_call.rs:111",
                files: &[("Cargo.toml", "[package]\nname = \"app\"\nversion = \"0.1.0\"\n[dependencies]\nnetlib = \"1\"\n"), ("src/lib.rs", "pub mod doc;\npub mod caller;\n"), ("src/doc.rs", "pub trait Documentable {\n    fn to_doc(self) -> u8;\n}\nimpl Documentable for netlib::EcoString {\n    fn to_doc(self) -> u8 { 0 }\n}\n"), ("src/caller.rs", "use crate::doc::Documentable;\nuse netlib::EcoString;\npub fn call(value: EcoString) {\n    value.to_doc();\n}\n")],
                from: "src/caller.rs", target: "EcoString::to_doc", imports: false,
            },
            Row {
                method: "IM", case: "typed value inherent method", value: 0.9, by: "instance-method",
                fork: "NM:13564", rust: "r/rust/calls/rust_named_type_call.rs:109",
                files: &[("src/lib.rs", "pub struct Item;\nimpl Item { pub fn show(&self) {} }\npub fn call(item: Item) { item.show(); }\n")],
                from: "src/lib.rs", target: "Item::show", imports: false,
            },
            Row {
                method: "IM", case: "alias inherent method", value: 0.9, by: "instance-method",
                fork: "NM:13548", rust: "r/rust/calls/rust_named_type_call.rs:70",
                files: &[("src/lib.rs", "pub struct Item<T>(T);\npub type TypedItem = Item<u8>;\nimpl TypedItem { pub fn show(&self) {} }\npub fn call(item: TypedItem) { item.show(); }\n")],
                from: "src/lib.rs", target: "TypedItem::show", imports: false,
            },
            Row {
                method: "IM", case: "derived trait method", value: 0.85, by: "instance-method",
                fork: "NM:29663", rust: "r/rust/calls/rust_derived_trait_method.rs:56",
                files: &[("src/lib.rs", "pub trait TypedPath {\n    fn with_query_params(self, q: u8) -> u8\n    where\n        Self: Sized,\n    {\n        q\n    }\n}\n\n#[derive(TypedPath, Debug)]\npub struct UsersShow {\n    pub id: u32,\n}\n\npub fn derived() -> u8 {\n    UsersShow { id: 1 }.with_query_params(2)\n}\n")],
                from: "src/lib.rs", target: "TypedPath::with_query_params", imports: false,
            },
            Row {
                method: "QN", case: "self method", value: 0.9, by: "qualified-name",
                fork: "NM:29409", rust: "r/rust/receivers/match_rust_self_call.rs:89",
                files: &[("src/lib.rs", "pub struct Item;\nimpl Item { pub fn show(&self) {} pub fn call(&self) { self.show(); } }\n")],
                from: "src/lib.rs", target: "Item::show", imports: false,
            },
            Row {
                method: "IM", case: "alias impl fallback", value: 0.85, by: "instance-method",
                fork: "NM:13598", rust: "r/rust/calls/rust_type_method_fallback.rs:25",
                files: &[("src/lib.rs", "pub struct Item<T>(T);\npub type TypedItem = Item<u8>;\nimpl TypedItem { pub fn show(&self) {} }\npub fn call(item: Item<u8>) { item.show(); }\n")],
                from: "src/lib.rs", target: "TypedItem::show", imports: false,
            },
            Row {
                method: "IM", case: "Pin pointee through as_mut", value: 0.9, by: "instance-method",
                fork: "NM:29544", rust: "r/rust/receivers/rust_lent_call.rs:103",
                files: &[("src/lib.rs", "use std::pin::Pin;\npub struct Sleep;\nimpl Sleep { pub fn reset(self: Pin<&mut Self>, at: u64) {} }\npub fn call(mut sleep: Pin<Box<Sleep>>) { sleep.as_mut().reset(1); }\n")],
                from: "src/lib.rs", target: "Sleep::reset", imports: false,
            },
            Row {
                method: "IM", case: "outside trait alias path", value: 0.7, by: "instance-method",
                fork: "NM:25441", rust: "r/name_match/method_call/method_name_strategy.rs:64",
                files: &[("src/lib.rs", "use std::io::Write as W;\npub struct Sink;\nimpl std::io::Write for Sink {\n    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> { Ok(buf.len()) }\n    fn flush(&mut self) -> std::io::Result<()> { Ok(()) }\n}\nfn drain(s: &mut Sink) { let _ = W::flush(s); }\n")],
                from: "src/lib.rs", target: "Sink::flush", imports: false,
            },
            Row {
                method: "IM", case: "outside trait alias with unrelated argument", value: 0.7, by: "instance-method",
                fork: "NM:25441", rust: "r/name_match/method_call/method_name_strategy.rs:64",
                files: &[("src/lib.rs", "use std::io::Write as W;\npub struct Sink;\npub struct Other;\nimpl std::io::Write for Sink {\n    fn flush(&mut self) {}\n}\nfn drain(s: &mut Other) { W::flush(s); }\n")],
                from: "src/lib.rs", target: "Sink::flush", imports: false,
            },
            Row {
                method: "IM", case: "outside trait alias receiver word", value: 0.65, by: "instance-method",
                fork: "NM:25535", rust: "r/name_match/method_call/method_name_strategy.rs:71",
                files: &[("src/lib.rs", "use std::io::Write as SINK;\npub struct Sink;\npub struct Other;\nimpl std::io::Write for Sink {\n    fn flush(&mut self) {}\n}\nimpl std::io::Write for Other {\n    fn flush(&mut self) {}\n}\nfn drain(s: &mut Sink) { SINK::flush(s); }\n")],
                from: "src/lib.rs", target: "Sink::flush", imports: false,
            },
            Row {
                method: "IM", case: "shared receiver unread Pin", value: 0.9, by: "instance-method",
                fork: "NM:29544", rust: "r/name_match/method_call/rust_shared_receiver_call.rs:53",
                files: &[("src/lib.rs", "use std::pin::Pin;\npub trait Schedule { fn schedule(&self); }\nimpl<P> Schedule for Pin<P> {\n    fn schedule(&self) {}\n}\npub fn run() {\n    let io: Pin<_> = make();\n    io.schedule();\n}\n")],
                from: "src/lib.rs", target: "Pin::schedule", imports: false,
            },
            Row {
                method: "IM", case: "shared receiver inferred type", value: 0.9, by: "instance-method",
                fork: "NM:24839", rust: "r/name_match/method_call/rust_shared_receiver_call.rs:81",
                files: &[("src/lib.rs", "pub struct Item;\nimpl Item { pub fn show(&self) {} }\npub fn run() {\n    let item= Item::make();\n    item.show();\n}\n")],
                from: "src/lib.rs", target: "Item::show", imports: false,
            },
            Row {
                method: "IM", case: "wrapper method before held type", value: 0.9, by: "instance-method",
                fork: "NM:13528", rust: "r/rust/calls/rust_wrapper_method.rs:59",
                files: &[("src/lib.rs", "use std::sync::Arc;\npub trait Schedule { fn schedule(&self, task: u32); }\npub struct Handle;\nimpl Schedule for Arc<Handle> {\n    fn schedule(&self, task: u32) {}\n}\npub fn run(handle: Arc<Handle>) { handle.schedule(1); }\n")],
                from: "src/lib.rs", target: "Arc::schedule", imports: false,
            },
            Row {
                method: "IM", case: "trait impl selected by first argument", value: 0.9, by: "instance-method",
                fork: "NM:13590", rust: "r/rust/calls/rust_trait_impl_call.rs:48",
                files: &[("src/lib.rs", "pub struct Bytes;\npub struct Text;\npub struct Codec;\npub trait Encoder<T> { fn encode(&self, value: T); }\nimpl Encoder<Bytes> for Codec {\n    fn encode(&self, value: Bytes) {}\n}\nimpl Encoder<Text> for Codec {\n    fn encode(&self, value: Text) {}\n}\npub fn run(codec: Codec, value: Bytes) { codec.encode(value); }\n")],
                from: "src/lib.rs", target: "Codec::encode", imports: false,
            },
            Row {
                method: "QN", case: "self method through wrapper", value: 0.9, by: "qualified-name",
                fork: "NM:29400", rust: "r/rust/receivers/match_rust_self_call.rs:89",
                files: &[("src/lib.rs", "use std::rc::Rc;\npub struct Runtime;\nimpl Runtime {\n    fn in_scope(&self) {}\n    pub fn handle_event(self: Rc<Self>) { self.in_scope(); }\n}\n")],
                from: "src/lib.rs", target: "Runtime::in_scope", imports: false,
            },
        ];
        check(rows, |row| {
            if row.case != "trait impl selected by first argument" {
                return store_found(row);
            }
            let index = store_index(row.files, row.imports, 10_000);
            let mut targets: Vec<_> = index.edges.iter().filter_map(|edge| {
                let source = index.nodes.iter().find(|n| n.id == edge.source)?;
                let target = index.nodes.iter().find(|n| n.id == edge.target)?;
                (source.name == "run" && target.qualified_name == row.target).then_some(target.start_line)
            }).collect();
            targets.sort();
            targets.dedup();
            if targets != [6] {
                return Vec::new();
            }
            edges_to(&index, row.from, row.target)
        });
    }),
    ("zit_rust_trait_alias_calls_without_an_edge", || {
        let cases = [
            ("ambiguous alias", "use std::io::Write as W;\npub struct Sink;\npub struct Other;\nimpl std::io::Write for Sink {\n    fn flush(&mut self) {}\n}\nimpl std::io::Write for Other {\n    fn flush(&mut self) {}\n}\nfn drain(s: &mut Sink) { W::flush(s); }\n", &["Sink::flush", "Other::flush"][..]),
            ("mixed-case alias", "use std::io::Write as IoW;\npub struct Sink;\nimpl std::io::Write for Sink {\n    fn flush(&mut self) {}\n}\nfn drain(s: &mut Sink) { IoW::flush(s); }\n", &["Sink::flush"][..]),
        ];
        let mut misses = Vec::new();
        for (case, source, targets) in cases {
            let index = store_index(&[("src/lib.rs", source)], false, 10_000);
            for target in targets {
                assert!(index.nodes.iter().any(|n| n.qualified_name == *target), "{case}: missing {target}");
                let seen = edges_to(&index, "src/lib.rs", target);
                if !seen.is_empty() {
                    misses.push(format!("{case} -> {target}: {seen:?}"));
                }
            }
        }
        assert!(misses.is_empty(), "{}", misses.join("\n"));
    }),
];
