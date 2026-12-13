//! Callback-edge synthesis, the interface-impl pass on real indexed Rust and Swift fixtures
//! (`support::synth_index`). Every expected value is read off the fork at 4fdda779:
//! src/resolution/callback-synthesizer.ts `interfaceOverrideEdges` (1740-1921) and override-parameters.ts.
//!
//! Ported fork tests: __tests__/resolution.test.ts 1145-1189 (a Rust union implementor), 1191-1242 (a generic impl,
//! #1588) and the fan-out half of 1398-1419 (a trait-object field, #1585/#1588; its typed-field call assertions are
//! receiver resolution, not synthesis, and its `Cargo.toml` is left out: the fan-out reads no crate map). The Swift,
//! cap, metadata and impl-above-struct cases are not fork tests; each rests on the fork lines it cites.

use ::resolve_interface::interface_override_edges;
use ::shared_model::{Edge, EdgeKind, NodeKind, Provenance};

use crate::support::synth_index::{metadata_json, SynthIndex};

/// The stored heuristic `calls` edges out of `id` (the fork tests' `synth(id)` / `callsFrom(...)` with
/// `provenance === 'heuristic'`).
fn synth(index: &SynthIndex, id: &str) -> Vec<Edge> {
    index
        .calls_out(id)
        .into_iter()
        .filter(|e| e.provenance == Some(Provenance::Heuristic))
        .collect()
}

fn synthesized_by(edge: &Edge) -> Option<&str> {
    edge.metadata.as_ref()?.get("synthesizedBy")?.as_str()
}

fn pair(source: &str, target: &str) -> (String, String) {
    (source.into(), target.into())
}

const GENERIC_IMPL: &str = "pub trait Source {\n    fn read(&mut self) -> usize;\n}\n\n\
pub struct FileSource { pub n: usize }\nimpl Source for FileSource {\n    fn read(&mut self) -> usize { self.n }\n}\n\n\
pub struct BufSource<T> { pub inner: T }\nimpl<T> Source for BufSource<T> {\n    fn read(&mut self) -> usize { 0 }\n}\n";

const VIEWS: &str = "class BaseView {\n    func layout() {}\n}\n\nclass CardView: BaseView {\n    override func layout() {}\n}\n";

pub(crate) const CASES: &[crate::Case] = &[
    // resolution.test.ts:1145-1189 (#1515): concreteKinds includes `union` (callback-synthesizer.ts:1805).
    ("rit_a_rust_trait_method_bridges_to_a_union_implementor", || {
        let index = SynthIndex::new(
            &[(
                "lib.rs",
                "pub union Reg { pub raw: u32 }\n\
             pub struct Ctl { pub n: u32 }\n\
             \n\
             pub trait Describe { fn describe(&self) -> String; }\n\
             \n\
             impl Describe for Reg { fn describe(&self) -> String { \"reg\".into() } }\n\
             impl Describe for Ctl { fn describe(&self) -> String { \"ctl\".into() } }\n",
            )],
            false,
        );
        index.synthesize();
        let trait_method = index.node("Describe::describe", NodeKind::Method);
        let union_impl = index.node("Reg::describe", NodeKind::Method);
        let struct_impl = index.node("Ctl::describe", NodeKind::Method);

        let synth = synth(&index, &trait_method.id);
        let targets: Vec<&str> = synth.iter().map(|e| e.target.as_str()).collect();
        assert!(
            targets.contains(&struct_impl.id.as_str()),
            "struct implementor should bridge"
        );
        assert!(
            targets.contains(&union_impl.id.as_str()),
            "union implementor should bridge"
        );
        let union_edge = synth
            .iter()
            .find(|e| e.target == union_impl.id)
            .expect("the union edge");
        assert_eq!(synthesized_by(union_edge), Some("interface-impl"));
    }),
    // resolution.test.ts:1191-1242 (#1588): fan-out from the declaration to both impls, each edge at the declaration's
    // line (`line: bm.startLine`, callback-synthesizer.ts:1876), and no edge out of either impl body.
    ("rit_a_generic_impl_is_reached_from_the_declaration_and_no_edge_starts_in_an_impl_body", || {
        let index = SynthIndex::new(&[("lib.rs", GENERIC_IMPL)], false);
        index.synthesize();
        let trait_method = index.node("Source::read", NodeKind::Method);
        assert_eq!(trait_method.start_line, 2);
        let file_impl = index.node("FileSource::read", NodeKind::Method);
        let buf_impl = index.node("BufSource::read", NodeKind::Method);

        let from_trait = synth(&index, &trait_method.id);
        let mut targets: Vec<&str> = from_trait.iter().map(|e| e.target.as_str()).collect();
        targets.sort();
        let mut want = vec![file_impl.id.as_str(), buf_impl.id.as_str()];
        want.sort();
        assert_eq!(targets, want);
        for e in &from_trait {
            assert_eq!(synthesized_by(e), Some("interface-impl"));
            assert_eq!(
                e.line,
                Some(2),
                "registered at the declaration, never at an impl body"
            );
        }
        assert!(synth(&index, &file_impl.id).is_empty());
        assert!(synth(&index, &buf_impl.id).is_empty());
    }),
    // resolution.test.ts:1398-1419, the fan-out half: dispatch continues from the trait declaration to both impls.
    ("rit_a_trait_declaration_reached_through_a_trait_object_fans_out_to_both_impls", || {
        let lib = format!(
            "{GENERIC_IMPL}\n\
         pub struct UsesFile {{ pub src: FileSource }}\nimpl UsesFile {{\n    pub fn go(&mut self) -> usize {{ self.src.read() }}\n}}\n\n\
         pub struct UsesBuf {{ pub src: BufSource<u8> }}\nimpl UsesBuf {{\n    pub fn go(&mut self) -> usize {{ self.src.read() }}\n}}\n\n\
         pub struct UsesDyn {{ pub src: Box<dyn Source> }}\nimpl UsesDyn {{\n    pub fn go(&mut self) -> usize {{ self.src.read() }}\n}}\n"
        );
        let index = SynthIndex::new(&[("src/lib.rs", &lib)], false);
        index.synthesize();
        let trait_method = index.node("Source::read", NodeKind::Method);
        let mut fan_out: Vec<String> = synth(&index, &trait_method.id)
            .iter()
            .map(|e| {
                index
                    .store()
                    .node_by_id(&e.target)
                    .expect("read")
                    .expect("a target")
                    .qualified_name
            })
            .collect();
        fan_out.sort();
        assert_eq!(fan_out, vec!["BufSource::read", "FileSource::read"]);
    }),
    // callback-synthesizer.ts:1758-1776: a Swift protocol's base methods are its own plus those of every Swift class-kind
    // node with its name (its extensions); concreteKinds class then struct (1805), so the class edge comes first.
    ("rit_a_swift_protocol_extension_default_links_to_a_conforming_class_and_struct", || {
        let index = SynthIndex::new(
            &[
                (
                    "Drawable.swift",
                    "protocol Drawable {\n    func draw()\n}\n\nextension Drawable {\n    func draw() {}\n}\n",
                ),
                (
                    "Circle.swift",
                    "class Circle: Drawable {\n    func draw() {}\n}\n",
                ),
                (
                    "Square.swift",
                    "struct Square: Drawable {\n    func draw() {}\n}\n",
                ),
            ],
            false,
        );
        let edges = index.run(interface_override_edges);
        assert_eq!(
            index.pairs(&edges),
            vec![
                pair("Drawable.swift:6", "Circle.swift:2"),
                pair("Drawable.swift:6", "Square.swift:2"),
            ]
        );
    }),
    // callback-synthesizer.ts:1816-1881: a class's supertype edge to a base class bridges each base method to the
    // same-named method of the class.
    ("rit_a_swift_base_class_method_links_to_its_override", || {
        let index = SynthIndex::new(&[("Views.swift", VIEWS)], false);
        let edges = index.run(interface_override_edges);
        assert_eq!(
            index.pairs(&edges),
            vec![pair("Views.swift:2", "Views.swift:6")]
        );
    }),
    // callback-synthesizer.ts:1872-1879: kind calls, line bm.startLine, provenance heuristic, metadata
    // { synthesizedBy, via: m.name, registeredAt: `${m.filePath}:${m.startLine}` } in that order; no column.
    ("rit_an_interface_edge_carries_the_forks_metadata", || {
        let index = SynthIndex::new(&[("Views.swift", VIEWS)], false);
        let edges = index.run(interface_override_edges);
        assert_eq!(edges.len(), 1);
        let e = &edges[0];
        assert_eq!(e.source, index.nodes_named("layout", "Views.swift")[0].id);
        assert_eq!(e.kind, EdgeKind::Calls);
        assert_eq!(e.provenance, Some(Provenance::Heuristic));
        assert_eq!(e.line, Some(2));
        assert_eq!(e.column, None);
        assert_eq!(
            metadata_json(e),
            r#"{"synthesizedBy":"interface-impl","via":"layout","registeredAt":"Views.swift:6"}"#
        );
    }),
    // callback-synthesizer.ts:1860-1861 and override-parameters.ts:79-81: an overloaded name goes through overrideFilter,
    // which returns every impl for a language outside PARAMETER_OVERRIDE_LANGUAGES (Swift), so each base overload links
    // both same-named methods.
    ("rit_a_swift_overloaded_name_links_every_overload", || {
        let index = SynthIndex::new(
            &[
                (
                    "Shape.swift",
                    "class Shape {\n    func scale(by factor: Double) {}\n    func scale(to size: Int) {}\n}\n",
                ),
                (
                    "Box.swift",
                    "class Box: Shape {\n    override func scale(by factor: Double) {}\n    override func scale(to size: Int) {}\n}\n",
                ),
            ],
            false,
        );
        assert_eq!(index.nodes_named("scale", "Shape.swift").len(), 2);
        let mut pairs = index.pairs(&index.run(interface_override_edges));
        pairs.sort();
        assert_eq!(
            pairs,
            vec![
                pair("Shape.swift:2", "Box.swift:2"),
                pair("Shape.swift:2", "Box.swift:3"),
                pair("Shape.swift:3", "Box.swift:2"),
                pair("Shape.swift:3", "Box.swift:3"),
            ]
        );
    }),
    // callback-synthesizer.ts:1851-1854, 1862 and 1880: `added` counts every edge of one (class, supertype) and stops at
    // MAX_CALLBACKS_PER_CHANNEL (40). Which 40 depends on the contains-edge order (by target id), so only the count and
    // the endpoints' files are pinned.
    ("rit_one_class_and_supertype_link_at_most_forty_methods", || {
        let mut base = String::from("class Base {\n");
        let mut derived = String::from("class Derived: Base {\n");
        for i in 0..41 {
            base.push_str(&format!("    func m{i}() {{}}\n"));
            derived.push_str(&format!("    override func m{i}() {{}}\n"));
        }
        base.push_str("}\n");
        derived.push_str("}\n");
        let index = SynthIndex::new(&[("Base.swift", &base), ("Derived.swift", &derived)], false);
        let pairs = index.pairs(&index.run(interface_override_edges));
        assert_eq!(pairs.len(), 40);
        assert!(pairs
            .iter()
            .all(|(s, t)| s.starts_with("Base.swift:") && t.starts_with("Derived.swift:")));
    }),
    // The fork's answer, pinned: kernel/src/rustlang.rs:11-18 gives an impl ABOVE its struct no `contains` edge (the
    // owner is the first EARLIER struct of the receiver's name), so `methodsOf(Late)` is empty
    // (callback-synthesizer.ts:1818) and the impl's method gets no interface-impl edge. `Early`, declared above its impl,
    // is the control that the pass ran for this trait.
    ("rit_a_rust_impl_written_above_its_struct_gets_no_interface_edge", || {
        let index = SynthIndex::new(
            &[(
                "lib.rs",
                "pub trait Greet {\n    fn hi(&self);\n}\n\
             impl Greet for Late {\n    fn hi(&self) {}\n}\n\
             pub struct Late;\n\
             pub struct Early;\n\
             impl Greet for Early {\n    fn hi(&self) {}\n}\n",
            )],
            false,
        );
        let late = index.node("Late::hi", NodeKind::Method);
        let early = index.node("Early::hi", NodeKind::Method);
        let edges = index.run(interface_override_edges);
        assert!(edges.iter().any(|e| e.target == early.id));
        assert!(!edges.iter().any(|e| e.target == late.id));
    }),
];
