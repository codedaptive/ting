use super::*;

fn expected_markdown(project: &IndexedProject, query: &str) -> (String, bool, bool) {
    let relevant = find_relevant_context(project, query, &FindRelevantContextOptions::default()).unwrap();
    let low = relevant.low_confidence;
    let context = build_task_context(query, relevant.subgraph, &BuildContextOptions::default(),
        &mut |node| Ok(::tool_node::handlers::node::node_code(project, node))).unwrap();
    let paths: Vec<String> = context.entry_points.iter().map(|n| n.file_path.clone())
        .chain(context.subgraph.nodes().iter().map(|n| n.file_path.clone()))
        .chain(context.code_blocks.iter().map(|b| b.file_path.clone())).collect();
    let predicate = project.graph().generated_file_predicate(&paths);
    let call_paths = build_call_paths_section(&context.subgraph);
    let has_call_paths = !call_paths.is_empty();
    let note = if low { build_low_confidence_note(&context.entry_points) } else { String::new() };
    let body = format!("{}{call_paths}{note}", format_context_as_markdown(&context, &*predicate));
    // SPEC-ting-server rule 53: one blank line, then the state read (no revision outside version control,
    // write 1 after the one cold build).
    (format!("{}\n\nIndex: no revision write 1\n", body.trim_end_matches('\n')), low, has_call_paths)
}

#[test]
fn rit_markdown_composes_formatter_and_call_paths_with_final_newline() {
    let dir = indexed_source("context-composition", concat!(
        "export function parseToken(t: string){ return parseTokenExpiry(t) + t.trim().length; }\n",
        "export function parseTokenExpiry(t: string){ return parseExpiryValue(t); }\n",
        "export function parseExpiryValue(t: string){ return Date.parse(t); }\n",
    ));
    let project = IndexedProject::open(&dir.path).unwrap();
    let (expected, _, has_call_paths) = expected_markdown(&project, "parseToken parseTokenExpiry parseExpiryValue");
    assert!(has_call_paths, "fixture must exercise the call-path section");
    assert_eq!(run(&["parseToken", "parseTokenExpiry", "parseExpiryValue"], &dir.path), (0, expected, String::new()));
    project.close().unwrap();
}

#[test]
fn rit_markdown_includes_low_confidence_note_when_retrieval_is_weak() {
    let dir = indexed("context-low-confidence");
    let project = IndexedProject::open(&dir.path).unwrap();
    let (expected, low, _) = expected_markdown(&project, "expiry banana");
    assert!(low, "fixture must produce low-confidence retrieval");
    assert_eq!(run(&["expiry", "banana"], &dir.path), (0, expected, String::new()));
    project.close().unwrap();
}
