use extract_base::sfc::extract_script_block;
use ::shared_model::Language;
use ::shared_model::NodeKind;
use ::shared_model::Severity;

fn units(text: &str) -> Vec<u16> {
    text.encode_utf16().collect()
}

#[test]
fn extracts_the_block_with_the_kernel_at_block_relative_lines() {
    let result = extract_script_block("a.vue", &units("\nfunction go(): void {}\n"), Language::Typescript);
    let go = result.nodes.iter().find(|n| n.name == "go").map(|n| (n.kind, n.start_line));
    assert_eq!(go, Some((NodeKind::Function, 2)));
    assert_eq!(result.nodes[0].id, "file:a.vue");
    assert!(result.errors.is_empty());
}

#[test]
fn a_block_the_kernel_declines_gives_a_warning_only() {
    let result = extract_script_block("a.svelte", &units("function (( {\n"), Language::Javascript);
    assert!(result.nodes.is_empty());
    assert_eq!(result.errors.len(), 1);
    assert_eq!(result.errors[0].severity, Severity::Warning);
    assert!(result.errors[0].message.starts_with("the kernel gave no result for a javascript script block: defer:"));
}
