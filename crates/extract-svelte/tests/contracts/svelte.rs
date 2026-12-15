use extract_svelte::extract_svelte;
use ::shared_model::EdgeKind;
use ::shared_model::NodeKind;
use ::shared_model::ReferenceKind;

fn calls_from(result: &::shared_model::ExtractionResult, name: &str) -> Vec<String> {
    let calls = ReferenceKind::Edge(EdgeKind::Calls);
    result
        .unresolved_references
        .iter()
        .filter(|r| r.reference_name == name && r.reference_kind == calls)
        .map(|r| r.from_node_id.clone())
        .collect()
}

/// The fork's `sfc-component-owns-script.test.ts`, "gives a Svelte instance script to the component, and a module
/// script to the file".
#[test]
fn an_instance_script_is_the_component_s_and_a_module_script_the_file_s() {
    let source = "<script context=\"module\">\n  preload();\n</script>\n<script module>\n  register();\n</script>\n<script>\n  import { onMount } from 'svelte';\n  onMount(() => fetchItems());\n</script>\n<p>items</p>\n";
    let result = extract_svelte("src/routes/+page.svelte", source);
    let component = result.nodes.iter().find(|n| n.kind == NodeKind::Component).map(|n| n.id.clone()).unwrap_or_default();
    assert_eq!(calls_from(&result, "onMount"), [component]);
    assert_eq!(calls_from(&result, "preload"), ["file:src/routes/+page.svelte"]);
    assert_eq!(calls_from(&result, "register"), ["file:src/routes/+page.svelte"]);
}

#[test]
fn template_calls_and_component_tags_are_the_component_s_and_runes_are_dropped() {
    let source = "<script lang=\"ts\">\n  let count = $state(0);\n  function inc(): void { count++; }\n</script>\n<Button onclick={inc}>{format(count)}</Button>\n<style>\n  <Fake/>\n</style>\n";
    let result = extract_svelte("Counter.svelte", source);
    let names: Vec<(&str, &str, u32)> = result
        .unresolved_references
        .iter()
        .filter(|r| r.line == 5)
        .map(|r| (r.reference_name.as_str(), r.reference_kind.as_str(), r.column))
        .collect();
    assert_eq!(names, [("format", "calls", 22), ("Button", "references", 1)]);
    assert!(result.unresolved_references.iter().all(|r| r.reference_name != "$state" && r.reference_name != "Fake"));
    let inc = result.nodes.iter().find(|n| n.name == "inc").map(|n| (n.kind, n.start_line, n.language.as_str()));
    assert_eq!(inc, Some((NodeKind::Function, 3, "svelte")));
}

/// A self-closing script in `<svelte:head>`, then the instance script.
const HEAD_SCRIPT: &str =
    "<svelte:head><script src={assetUrl('/analytics.js')} /></svelte:head>\n<Widget />\n<script>\n  let a = 1;\n</script>\n";

#[test]
fn a_call_in_a_self_closing_script_s_attribute_is_the_component_s() {
    let result = extract_svelte("Page.svelte", HEAD_SCRIPT);
    let component = result.nodes.iter().find(|n| n.kind == NodeKind::Component).map(|n| n.id.clone()).unwrap_or_default();
    assert_eq!(calls_from(&result, "assetUrl"), [component]);
}

#[test]
fn a_tag_after_a_self_closing_script_is_a_reference() {
    let result = extract_svelte("Page.svelte", HEAD_SCRIPT);
    let widget: Vec<(&str, u32)> = result
        .unresolved_references
        .iter()
        .filter(|r| r.reference_name == "Widget")
        .map(|r| (r.reference_kind.as_str(), r.line))
        .collect();
    assert_eq!(widget, [("references", 2)]);
}
