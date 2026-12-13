//! Resolve's Rust receiver readers over the whole extractor and resolver (`Graph`): five calls the fork reads from
//! what is written before the dot. Each is an integration test: extract's Rust extractor makes the nodes and
//! references, and resolve's name matcher binds them.
//!
//! Cases 1 and 5 pin the fork's answer (4fdda779), which is wrong: a std range's `contains` and a `String`'s
//! `as_bytes` are not project methods. Resolve's ignored tests hold the correct answer, no edge; these two change
//! with them when the fork bugs are fixed after parity.

use crate::support::e2e::Graph;
use ::shared_model::EdgeKind;
use ::shared_model::Language;

const MANIFEST: &str = "[package]\nname = \"app\"\nversion = \"0.1.0\"\n";

/// The `calls` edges out of the Rust function or method `caller` in `file`, as (target qualified name, confidence,
/// resolvedBy), sorted.
fn calls(g: &Graph, file: &str, caller: &str) -> Vec<(String, Option<f64>, Option<String>)> {
    let from: Vec<_> = g
        .nodes()
        .iter()
        .filter(|n| n.file_path == file && n.name == caller && n.language == Language::Rust)
        .collect();
    assert_eq!(from.len(), 1, "one Rust function or method named {caller} in {file}");
    let mut out: Vec<_> = g
        .all_edges()
        .iter()
        .filter(|e| e.source == from[0].id && e.kind == EdgeKind::Calls)
        .filter_map(|e| {
            let target = g.nodes().iter().find(|n| n.id == e.target)?;
            let meta = e.metadata.as_ref();
            Some((
                target.qualified_name.clone(),
                meta.and_then(|m| m.get("confidence")?.as_f64()),
                meta.and_then(|m| Some(m.get("resolvedBy")?.as_str()?.to_string())),
            ))
        })
        .collect();
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

/// The references out of `caller` that nothing resolved, by name.
fn unresolved(g: &Graph, caller: &str) -> Vec<String> {
    let ids: Vec<_> = g.nodes().iter().filter(|n| n.name == caller).map(|n| n.id.clone()).collect();
    g.failed().iter().filter(|r| ids.contains(&r.from_node_id)).map(|r| r.reference_name.clone()).collect()
}

fn edge(target: &str, confidence: f64, resolved_by: &str) -> (String, Option<f64>, Option<String>) {
    (target.to_string(), Some(confidence), Some(resolved_by.to_string()))
}

pub(crate) const CASES: &[crate::Case] = &[
    // Case 1 (fork rustFieldChainAt, name-matcher.ts:29720-29731; exact name :14766). A paren group that is not a whole
    // field chain gives no receiver, so the call falls to name matching and takes the lone project `contains`.
    // Fork bug: the correct answer is no edge.
    ("rit_a_range_in_parens_binds_contains_by_exact_name_as_the_fork_does", || {
        let g = Graph::index(&[
            ("Cargo.toml", MANIFEST),
            (
                "src/lib.rs",
                "pub struct Ledger;\nimpl Ledger {\n    pub fn contains(&self, x: &u8) -> bool { true }\n}\npub fn f(m: u8) -> bool {\n    (1..=12).contains(&m)\n}\n",
            ),
        ]);
        let found = calls(&g, "src/lib.rs", "f");
        assert_eq!(found.iter().map(|c| (c.0.as_str(), c.2.as_deref())).collect::<Vec<_>>(), [("Ledger::contains", Some("exact-match"))]);
    }),
    // Case 2 (fork rustFieldChainAt, name-matcher.ts:29708-29768). A whole field chain in parens is still the written
    // receiver: `(self.a.b).f()` reaches `B::f` through the field types, not the namesake `C::f`.
    ("rit_a_whole_field_chain_in_parens_binds_through_the_written_receiver", || {
        let g = Graph::index(&[
            ("Cargo.toml", MANIFEST),
            (
                "src/lib.rs",
                "pub struct B;\nimpl B {\n    pub fn f(&self) {}\n}\npub struct C;\nimpl C {\n    pub fn f(&self) {}\n}\npub struct A {\n    b: B,\n}\npub struct S {\n    a: A,\n}\nimpl S {\n    pub fn run(&self) {\n        (self.a.b).f();\n    }\n}\n",
            ),
        ]);
        let found = calls(&g, "src/lib.rs", "run");
        assert_eq!(found.iter().map(|c| c.0.as_str()).collect::<Vec<_>>(), ["B::f"], "{found:?}");
    }),
    // Case 3 (fork rustPatternDeclaration, name-matcher.ts:12998-13018). `Self::Pair(l, r)` reads its owner through the
    // enclosing impl's enum, so `l` and `r` are `Box<E>` and both calls bind `E::ev` as instance methods at 0.9.
    ("rit_self_variant_bindings_bind_both_calls_to_the_enum_method", || {
        let g = Graph::index(&[
            ("Cargo.toml", MANIFEST),
            (
                "src/lib.rs",
                "pub enum E {\n    Pair(Box<E>, Box<E>),\n    Leaf,\n}\nimpl E {\n    pub fn ev(&self) -> u8 {\n        match self { Self::Pair(l, r) => l.ev() + r.ev(), Self::Leaf => 0 }\n    }\n}\n",
            ),
        ]);
        let found = calls(&g, "src/lib.rs", "ev");
        assert!(!found.is_empty(), "no call out of ev");
        assert!(found.iter().all(|c| *c == edge("E::ev", 0.9, "instance-method")), "{found:?}");
        assert_eq!(unresolved(&g, "ev").iter().filter(|name| name.ends_with("ev")).count(), 0, "{:?}", unresolved(&g, "ev"));
    }),
    // Case 4 (fork rustValueType, name-matcher.ts:12480-12489). A call through a field held in parens is not a whole
    // value, so `content_hash` is untyped and the receiver word picks `ContentHash::bytes` at 0.65, not `Other::bytes`.
    ("rit_a_value_from_a_called_field_binds_by_receiver_word", || {
        let g = Graph::index(&[
            ("Cargo.toml", MANIFEST),
            (
                "src/lib.rs",
                "pub struct ContentHash;\nimpl ContentHash {\n    pub fn bytes(&self) {}\n}\npub struct Other;\nimpl Other {\n    pub fn bytes(&self) {}\n}\npub struct Store {\n    hash_provider: fn(u8, u8) -> ContentHash,\n}\nimpl Store {\n    pub fn run(&self, x: u8) {\n        let content_hash = (self.hash_provider)(x, x);\n        content_hash.bytes();\n    }\n}\n",
            ),
        ]);
        assert_eq!(calls(&g, "src/lib.rs", "run"), [edge("ContentHash::bytes", 0.65, "instance-method")]);
    }),
    // Case 5 (fork rustValueType, name-matcher.ts:12481). The fork types only a whole literal, so `"x".to_string()`
    // leaves `content` untyped and the receiver word picks `ContentHash::as_bytes` at 0.65. Fork bug: the correct
    // answer is no edge, since `content` is a `String`.
    ("rit_a_string_from_to_string_binds_as_bytes_by_receiver_word_as_the_fork_does", || {
        let g = Graph::index(&[
            ("Cargo.toml", MANIFEST),
            (
                "src/lib.rs",
                "pub struct ContentHash;\nimpl ContentHash {\n    pub fn as_bytes(&self) {}\n}\npub struct Other;\nimpl Other {\n    pub fn as_bytes(&self) {}\n}\nfn consume(_: &[u8]) {}\npub fn run() {\n    let content = \"x\".to_string();\n    consume(content.as_bytes());\n}\n",
            ),
        ]);
        let found = calls(&g, "src/lib.rs", "run");
        assert!(found.contains(&edge("ContentHash::as_bytes", 0.65, "instance-method")), "{found:?}");
        assert!(!found.iter().any(|c| c.0 == "Other::as_bytes"), "{found:?}");
    }),
];
