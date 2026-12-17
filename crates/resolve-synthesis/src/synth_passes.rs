//! The fork's SYNTH_PASSES restricted to its nine ported rows, in merge order (4fdda779
//! callback-synthesizer.ts:5352-5439): testRequestEdges, jsxEdges, svelteKitEdges, pascalEdges, ifaceEdges,
//! mybatisEdges, constAliasEdges, svelteKitPageEdges, svelteKitLinkEdges. The other rows belong to later requests.

use std::collections::BTreeSet;

use resolve_const_alias::const_alias_edges;
use resolve_interface::interface_override_edges;
use resolve_jsx_candidates::is_js_family;
use resolve_jsx_tags::jsx_child_edges;
use resolve_mybatis::mybatis_java_xml_edges;
use resolve_pascal_form::pascal_form_edges;
use resolve_sveltekit::{sveltekit_link_edges, sveltekit_load_edges, sveltekit_page_component_edges};
use resolve_test_request::test_request_edges;
use resolve_synthesis_graph::SynthPass;
use ::shared_model::Language;

/// The ported registry rows and their fork language gates (4fdda779 callback-synthesizer.ts:5365, 5368, 5370, 5371,
/// 5377-5381, 5396-5399, 5403, 5438-5439). The merge keeps the first edge of a pair, so testRequestEdges' edge wins over
/// the later rows' and jsxEdges' over ifaceEdges' for the same endpoints, as in the fork.
pub fn synth_passes() -> &'static [SynthPass] {
    static PASSES: [SynthPass; 9] = [
        SynthPass {
            name: "testRequestEdges",
            gate: |languages| {
                languages.iter().any(|language| matches!(language, Language::Java | Language::Kotlin | Language::Php))
            },
            run: test_request_edges,
        },
        SynthPass {
            name: "jsxEdges",
            gate: |languages| languages.iter().any(|&language| is_js_family(language)),
            run: jsx_child_edges,
        },
        SynthPass {
            name: "svelteKitEdges",
            gate: |languages| languages.contains(&Language::Svelte),
            run: sveltekit_load_edges,
        },
        SynthPass {
            name: "pascalEdges",
            gate: |_| true,
            run: pascal_form_edges,
        },
        SynthPass {
            name: "ifaceEdges",
            gate: |languages| {
                languages.iter().any(|&language| {
                    is_js_family(language)
                        || matches!(
                            language,
                            Language::Java
                                | Language::Kotlin
                                | Language::Csharp
                                | Language::Swift
                                | Language::Scala
                                | Language::Go
                                | Language::Rust
                                | Language::Arkts
                        )
                })
            },
            run: interface_override_edges,
        },
        SynthPass {
            name: "mybatisEdges",
            gate: mybatis_gate,
            run: mybatis_java_xml_edges,
        },
        SynthPass {
            name: "constAliasEdges",
            gate: |languages| languages.iter().any(|&language| is_js_family(language)),
            run: const_alias_edges,
        },
        SynthPass {
            name: "svelteKitPageEdges",
            gate: |languages| languages.contains(&Language::Svelte),
            run: sveltekit_page_component_edges,
        },
        SynthPass {
            name: "svelteKitLinkEdges",
            gate: |languages| languages.contains(&Language::Svelte),
            run: sveltekit_link_edges,
        },
    ];
    &PASSES
}

/// A Java or Kotlin mapper and an XML file (4fdda779 callback-synthesizer.ts:5397).
fn mybatis_gate(languages: &BTreeSet<Language>) -> bool {
    let jvm = languages.contains(&Language::Java) || languages.contains(&Language::Kotlin);
    jvm && languages.contains(&Language::Xml)
}
