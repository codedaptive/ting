// codechi:test rit
//! Ported registry order and language gates (4fdda779 callback-synthesizer.ts:5365,5368,5370,5371,5377-5381,5396-5399,
//! 5403,5438-5439).

use std::collections::BTreeSet;
use super::{synth_passes, synthesize_callback_edges, SynthPass, SynthesisGraph};
use ::resolve_base::context::MemoryContext;
use ::shared::{Edge, EdgeKind, Language, Node, NodeKind, Provenance};

#[test]
fn zut_registry_has_nine_passes_in_merge_order() {
    // 4fdda779 callback-synthesizer.ts:5365,5368,5370,5371,5377-5381,5396-5399,5403,5438-5439
    assert_eq!(synth_passes().iter().map(|p| p.name).collect::<Vec<_>>(), ["testRequestEdges", "jsxEdges", "svelteKitEdges", "pascalEdges", "ifaceEdges", "mybatisEdges", "constAliasEdges", "svelteKitPageEdges", "svelteKitLinkEdges"]);
    assert!(std::ptr::eq(synth_passes(), synth_passes()));
}

#[test]
fn zut_test_request_gate_requires_java_kotlin_or_php() {
    // 4fdda779 callback-synthesizer.ts:5365
    let gate = synth_passes().iter().find(|p| p.name == "testRequestEdges").unwrap().gate;
    for language in [Language::Java, Language::Kotlin, Language::Php] {
        assert!(gate(&BTreeSet::from([language])), "{language}");
    }
    assert!(gate(&BTreeSet::from([Language::Typescript, Language::Php])));
    assert!(!gate(&BTreeSet::from([Language::Typescript])));
    assert!(!gate(&BTreeSet::new()));
}

#[test]
fn zut_sveltekit_gate_requires_svelte() {
    // 4fdda779 callback-synthesizer.ts:5370
    let gate = synth_passes().iter().find(|p| p.name == "svelteKitEdges").unwrap().gate;
    assert!(gate(&BTreeSet::from([Language::Svelte])));
    assert!(gate(&BTreeSet::from([Language::Svelte, Language::Typescript])));
    assert!(!gate(&BTreeSet::from([Language::Typescript])));
    assert!(!gate(&BTreeSet::new()));
}

#[test]
fn zut_pascal_gate_is_always_open() {
    // 4fdda779 callback-synthesizer.ts:5371: gate ALWAYS
    let gate = synth_passes().iter().find(|p| p.name == "pascalEdges").unwrap().gate;
    assert!(gate(&BTreeSet::new()));
}

#[test]
fn zut_sveltekit_page_gate_requires_svelte() {
    let gate = synth_passes().iter().find(|p| p.name == "svelteKitPageEdges").unwrap().gate;
    assert!(gate(&BTreeSet::from([Language::Svelte])));
    assert!(!gate(&BTreeSet::from([Language::Typescript])));
}

#[test]
fn zut_sveltekit_link_gate_requires_svelte() {
    let gate = synth_passes().iter().find(|p| p.name == "svelteKitLinkEdges").unwrap().gate;
    assert!(gate(&BTreeSet::from([Language::Svelte])));
    assert!(!gate(&BTreeSet::from([Language::Typescript])));
}

#[test]
fn interface_gate_keeps_all_fork_languages() {
    // 4fdda779 callback-synthesizer.ts:5377-5381
    let gate = synth_passes().iter().find(|p| p.name == "ifaceEdges").unwrap().gate;
    for language in [Language::Java, Language::Kotlin, Language::Csharp, Language::Swift, Language::Scala,
        Language::Go, Language::Rust, Language::Arkts, Language::Typescript, Language::Javascript, Language::Tsx, Language::Jsx] {
        assert!(gate(&BTreeSet::from([language])), "{language}");
    }
    assert!(!gate(&BTreeSet::new()));
    assert!(!gate(&BTreeSet::from([Language::Python])));
    assert!(gate(&BTreeSet::from([Language::Python, Language::Rust])));
}

#[test]
fn jsx_gate_accepts_only_js_family() {
    // 4fdda779 callback-synthesizer.ts:5368
    let gate = synth_passes().iter().find(|p| p.name == "jsxEdges").unwrap().gate;
    for language in [Language::Typescript, Language::Javascript, Language::Tsx, Language::Jsx] {
        assert!(gate(&BTreeSet::from([language])), "{language}");
    }
    for language in [Language::Python, Language::Java] {
        assert!(!gate(&BTreeSet::from([language])), "{language}");
    }
}

#[test]
fn const_alias_gate_accepts_only_js_family() {
    // 4fdda779 callback-synthesizer.ts:5403: has(...JS_FAMILY)
    let gate = synth_passes().iter().find(|p| p.name == "constAliasEdges").unwrap().gate;
    for language in [Language::Typescript, Language::Javascript, Language::Tsx, Language::Jsx] {
        assert!(gate(&BTreeSet::from([language])), "{language}");
    }
    for language in [Language::Python, Language::Java] {
        assert!(!gate(&BTreeSet::from([language])), "{language}");
    }
    assert!(!gate(&BTreeSet::new()));
}

#[test]
fn mybatis_gate_requires_jvm_mapper_and_xml() {
    // 4fdda779 callback-synthesizer.ts:5396-5399
    let gate = synth_passes().iter().find(|p| p.name == "mybatisEdges").unwrap().gate;
    for languages in [vec![Language::Java, Language::Xml], vec![Language::Kotlin, Language::Xml]] {
        assert!(gate(&languages.into_iter().collect()));
    }
    for languages in [vec![Language::Xml], vec![Language::Java], vec![Language::Kotlin], vec![Language::Python, Language::Xml]] {
        assert!(!gate(&languages.into_iter().collect()));
    }
}

/// A TypeScript project with no nodes or edges: every ported gate but mybatis's is open.
struct TypescriptProject;

impl SynthesisGraph for TypescriptProject {
    fn nodes_of_kind(&self, _: NodeKind) -> Vec<Node> { vec![] }
    fn edges_out(&self, _: &str, _: &[EdgeKind]) -> Vec<Edge> { vec![] }
    fn edges_in(&self, _: &str, _: &[EdgeKind]) -> Vec<Edge> { vec![] }
    fn node_by_id(&self, _: &str) -> Option<Node> { None }
    fn nodes_by_name(&self, _: &str) -> Vec<Node> { vec![] }
    fn file_languages(&self) -> BTreeSet<Language> { BTreeSet::from([Language::Typescript]) }
}

fn tagged(source: &str, target: &str, by: &str) -> Edge {
    Edge {
        source: source.into(),
        target: target.into(),
        kind: EdgeKind::Calls,
        metadata: Some(serde_json::Map::from_iter([("synthesizedBy".into(), by.into())])),
        line: None,
        column: None,
        provenance: Some(Provenance::Heuristic),
    }
}

#[test]
fn a_jsx_edge_wins_over_an_interface_edge_for_the_same_pair() {
    // 4fdda779 callback-synthesizer.ts:5346-5348: the first-seen dedup follows SYNTH_PASSES, and jsxEdges (:5368)
    // runs before ifaceEdges (:5377-5381). Each registry row keeps its place and gate; its producer is a stand-in.
    let passes: Vec<SynthPass> = synth_passes()
        .iter()
        .map(|pass| SynthPass {
            name: pass.name,
            gate: pass.gate,
            run: match pass.name {
                "jsxEdges" => |_, _| vec![tagged("parent", "child", "jsx-render")],
                "ifaceEdges" => |_, _| vec![tagged("parent", "child", "interface-impl"), tagged("base", "impl", "interface-impl")],
                _ => pass.run,
            },
        })
        .collect();
    assert_eq!(
        synthesize_callback_edges(&TypescriptProject, &MemoryContext::default(), &passes),
        vec![tagged("parent", "child", "jsx-render"), tagged("base", "impl", "interface-impl")]
    );
}
