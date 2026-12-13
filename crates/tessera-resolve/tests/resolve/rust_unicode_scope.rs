//! Rust's kernel and stored graph use UTF-16 columns, while the resolver's text scans use UTF-8 bytes. The boundary
//! must be converted on the original line, not the byte-preserving blanked text, without rewriting edge metadata.

use crate::support::e2e::Graph;
use ::shared_model::EdgeKind;

fn inline_graph() -> Graph {
    Graph::index(&[
        ("Cargo.toml", "[package]\nname = \"app\"\n"),
        ("src/lib.rs", "const TEXT: &str = \"🦀Я\"; mod inner{pub struct Thing;}\npub fn local() -> crate::inner::Thing { todo!() }\npub fn missing() -> crate::Thing { todo!() }\n"),
    ])
}

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_utf16_columns_reach_scoped_aliases_and_preserve_the_emitted_edge_position", || {
        for literal in ["Я", "🦀", "🦀Я"] {
            let caller = format!("pub fn caller() {{ let text = \"{literal}\"; {{ use crate::util::take as consume; consume(); }} }}\n");
            let g = Graph::index(&[
                ("Cargo.toml", "[package]\nname = \"app\"\n"),
                ("src/lib.rs", "pub mod caller; pub mod util;\n"),
                ("src/util.rs", "pub fn take() {}\n"),
                ("src/caller.rs", &caller),
            ]);
            assert_eq!(
                g.calls_of("src/caller.rs", "caller"),
                ["function take src/util.rs:1"],
                "{literal}"
            );
            let calls = g.out_of(
                |n| n.file_path == "src/caller.rs" && n.name == "caller",
                &[EdgeKind::Calls],
            );
            assert_eq!(calls.len(), 1);
            let byte = caller.rfind("consume()").unwrap();
            assert_eq!(
                calls[0].0.column,
                Some(caller[..byte].encode_utf16().count() as u32)
            );
        }
    }),
    ("rit_utf16_node_columns_keep_inline_items_in_their_declaring_module", || {
        let g = inline_graph();
        let found = g.out_of(|n| n.name == "local", &[EdgeKind::References]);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].1.id, g.node_in("src/lib.rs", "Thing").id);
    }),
    // Fork f2b04c92 name-matcher.ts:9418 admits `seg === 'crate'` without checking that the root declares the item.
    ("rit_fork_a_missing_crate_root_path_still_reaches_the_inline_item", || {
        let g = inline_graph();
        let found = g.out_of(|n| n.name == "missing", &[EdgeKind::References]);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].1.id, g.node_in("src/lib.rs", "Thing").id);
    }),
    ("rit_utf16_text_before_a_call_does_not_move_local_binding_or_std_path_boundaries", || {
        let g = Graph::index(&[
            ("Cargo.toml", "[package]\nname = \"app\"\n"),
            ("src/lib.rs", "pub mod util; pub mod caller; pub mod errors;\n"),
            ("src/util.rs", "pub fn take() {}\n"),
            ("src/errors.rs", "pub struct Error;\n"),
            ("src/caller.rs", "use crate::util::take;\npub fn local() { let text = \"🦀Я\"; let take = || {}; take(); }\npub fn before() { let text = \"🦀Я\"; take(); let take = || {}; }\npub fn outside() { let text = \"🦀Я\"; let e: std::io::Error = todo!(); }\n"),
        ]);
        assert!(g.calls_of("src/caller.rs", "local").is_empty());
        assert_eq!(
            g.calls_of("src/caller.rs", "before"),
            ["function take src/util.rs:1"]
        );
        assert!(g
            .targets_of("src/caller.rs", "Error", &[EdgeKind::References])
            .is_empty());
    }),
];

pub(crate) const IGNORED: &[crate::Case] = &[
    // Ignored: "fork-wrong: f2b04c92:9418 accepts crate:: without verifying the root module's item"
    ("rit_correct_a_missing_crate_root_path_does_not_reach_an_inline_item", || {
        let g = inline_graph();
        let targets = |name: &str| {
            g.out_of(|n| n.name == name, &[EdgeKind::References])
                .into_iter()
                .filter(|(_, t)| t.name == "Thing")
                .count()
        };
        assert_eq!(targets("missing"), 0);
    }),
];
