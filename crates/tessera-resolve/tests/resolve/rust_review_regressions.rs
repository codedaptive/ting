//! Regressions for the first Rust suites (crate-path calls, reference contracts, nested functions): valid non-ASCII
//! impl headers cannot panic a qualified associated-type lookup, and an aliased cfg-duplicate follows discovery order,
//! not the lexical order of hashed node IDs. Neither needs the typed-receiver readers.

use crate::support::e2e::Graph;
use ::shared_model::EdgeKind;
use ::shared_model::NodeKind;

#[test]
fn rit_a_non_ascii_impl_header_does_not_panic_associated_type_resolution() {
    let indexed = std::panic::catch_unwind(|| {
        Graph::index(&[
        ("Cargo.toml", "[package]\nname = \"app\"\n"),
        ("src/lib.rs", "pub trait Listener { type Io; }\npub struct Ready;\nimpl Listener for Ready /* Я 🦀 */ {\ntype Io = String;\n}\npub fn value() -> <Ready as Listener>::Io { todo!() }\n"),
    ])
    });
    assert!(
        indexed.is_ok(),
        "a valid non-ASCII impl header must not panic the resolver"
    );
    let g = indexed.unwrap();
    let targets: Vec<_> = g
        .out_of(|n| n.name == "value", &[EdgeKind::References])
        .into_iter()
        .filter(|(_, n)| n.name == "Io")
        .map(|(_, n)| format!("{} {}:{}", n.qualified_name, n.file_path, n.start_line))
        .collect();
    assert_eq!(targets, ["Ready::Io src/lib.rs:4"]);
}

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_an_aliased_cfg_duplicate_chooses_the_first_declaration_even_when_its_id_sorts_last", || {
        let g = Graph::index(&[
            ("Cargo.toml", "[package]\nname = \"app\"\n"),
            ("src/lib.rs", "pub mod duplicate; pub mod caller;\n"),
            (
                "src/duplicate.rs",
                "#[cfg(unix)]\npub fn take() {}\n#[cfg(windows)]\npub fn take() {}\n",
            ),
            (
                "src/caller.rs",
                "use crate::duplicate::take as consume;\npub fn caller() { consume(); }\npub fn again() { consume(); }\n",
            ),
        ]);
        let declaration = |line| {
            g.nodes()
                .iter()
                .find(|n| {
                    n.file_path == "src/duplicate.rs"
                        && n.kind == NodeKind::Function
                        && n.start_line == line
                })
                .unwrap()
        };
        assert!(
            declaration(2).id > declaration(4).id,
            "fixture must oppose discovery and hashed-ID order"
        );
        assert_eq!(
            g.calls_of("src/caller.rs", "caller"),
            ["function take src/duplicate.rs:2"]
        );
        // A second caller uses the same visible-use memo entry, preserving the first answer's order.
        assert_eq!(
            g.calls_of("src/caller.rs", "again"),
            ["function take src/duplicate.rs:2"]
        );
    }),
];
