//! Callback-edge synthesis: the interface pass's language gate (4fdda779 callback-synthesizer.ts:5377-5381),
//! and `synthesize_store` on small Swift and Rust projects (`support::synth_index`), which stores the interface
//! edges and returns their count (4fdda779 callback-synthesizer.ts:5699-5719).

use std::collections::BTreeSet;

use ::resolve_interface::interface_override_edges;
use ::resolve_synthesis::synth_passes;
use ::shared_model::{Edge, Language, Provenance};

use crate::support::synth_index::{metadata_json, SynthIndex};

/// Each edge as one comparable row: endpoints, kind, line, column, provenance, metadata text.
fn rows(edges: &[Edge]) -> Vec<String> {
    let mut out: Vec<String> = edges
        .iter()
        .map(|e| {
            format!(
                "{} {} -> {} @{:?}:{:?} {:?} {}",
                e.kind.as_str(),
                e.source,
                e.target,
                e.line,
                e.column,
                e.provenance,
                metadata_json(e)
            )
        })
        .collect();
    out.sort();
    out
}

const SWIFT: [(&str, &str); 2] = [
    (
        "Drawable.swift",
        "protocol Drawable {\n    func draw()\n}\n\nextension Drawable {\n    func draw() {}\n}\n",
    ),
    (
        "Circle.swift",
        "class Circle: Drawable {\n    func draw() {}\n}\n",
    ),
];

const RUST: (&str, &str) = (
    "src/lib.rs",
    "pub trait Source {\n    fn read(&mut self) -> usize;\n}\n\n\
pub struct FileSource { pub n: usize }\nimpl Source for FileSource {\n    fn read(&mut self) -> usize { self.n }\n}\n",
);

/// Every stored synthesized edge: synthesizedBy interface-impl (callback-synthesizer.ts:1878), provenance heuristic
/// (:1877), and no `resolvedBy`, which only a resolved reference's edge carries.
fn assert_stored_edges_are_interface_impl(index: &SynthIndex) {
    index.synthesize();
    let stored = index.synthesized();
    assert!(!stored.is_empty());
    for e in &stored {
        let metadata = e.metadata.as_ref().expect("metadata");
        assert_eq!(metadata["synthesizedBy"], "interface-impl", "{e:?}");
        assert_eq!(e.provenance, Some(Provenance::Heuristic), "{e:?}");
        assert!(!metadata.contains_key("resolvedBy"), "{e:?}");
    }
}

pub(crate) const CASES: &[crate::Case] = &[
    // 4fdda779 callback-synthesizer.ts:5379: interface language gate.
    ("the_named_interface_pass_keeps_its_language_gate", || {
        let gate = synth_passes().iter().find(|p| p.name == "ifaceEdges").unwrap().gate;
        assert!(gate(&BTreeSet::from([Language::Swift])));
        assert!(gate(&BTreeSet::from([Language::Rust])));
        assert!(!gate(&BTreeSet::from([Language::Python])));
        assert!(!gate(&BTreeSet::new()));
        for language in [
            Language::Java,
            Language::Kotlin,
            Language::Csharp,
            Language::Scala,
            Language::Go,
            Language::Arkts,
            Language::Typescript,
            Language::Javascript,
            Language::Tsx,
            Language::Jsx,
        ] {
            assert!(gate(&BTreeSet::from([language])), "{language}");
        }
    }),
    // 4fdda779 callback-synthesizer.ts:5699-5719: these Swift and Rust inputs enable only the interface pass.
    ("rit_synthesize_store_writes_what_the_interface_pass_gives_and_returns_the_count", || {
        let index = SynthIndex::new(&[SWIFT[0], SWIFT[1], RUST], false);
        let expected = index.run(interface_override_edges);
        assert_eq!(expected.len(), 2);
        assert!(index.synthesized().is_empty());

        let count = index.synthesize();
        assert_eq!(count, expected.len());
        assert_eq!(rows(&index.synthesized()), rows(&expected));
    }),
    ("rit_every_stored_synthesized_edge_of_swift_input_is_a_plain_interface_impl_edge", || {
        assert_stored_edges_are_interface_impl(&SynthIndex::new(&SWIFT, false));
    }),
    ("rit_every_stored_synthesized_edge_of_rust_input_is_a_plain_interface_impl_edge", || {
        assert_stored_edges_are_interface_impl(&SynthIndex::new(&[RUST], false));
    }),
];
