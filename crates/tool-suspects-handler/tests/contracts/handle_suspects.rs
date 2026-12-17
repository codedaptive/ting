use project_fake::{edge, node, FakeProject};
use graph_data::StoreBatch;
use tool_protocol::ToolResult;
use serde_json::{json, Value};
use tool_suspects_handler::handlers::suspects::handle_suspects;

fn answer(project: &FakeProject, args: Value) -> ToolResult {
    handle_suspects(project, args.as_object().unwrap(), None)
}

fn empty_project(tag: &str) -> FakeProject {
    FakeProject::new(tag)
}

#[test]
fn rit_empty_project_answers_no_suspects() {
    let root = empty_project("suspects-empty-text");
    let result = answer(&root, json!({}));
    assert_eq!(
        result.content[0].text,
        "No suspect call edges.\n\n\
        May be missing edges: the index's last build or sync did not finish\nIndex: no revision write 0"
    );
    assert!(!result.is_error);
}

#[test]
fn limit_zero_is_success_guidance() {
    let root = empty_project("suspects-limit-zero");
    let result = answer(&root, json!({"limit": 0}));
    assert_eq!(result.content[0].text, "✗ limit must be a positive integer or \"all\".");
    assert!(!result.is_error);
}

#[test]
fn rit_empty_project_json_lists_no_suspects() {
    let root = empty_project("suspects-empty-json");
    let result = answer(&root, json!({"format": "json"}));
    let folder = serde_json::to_string("").unwrap();
    assert_eq!(
        result.content[0].text,
        format!(
            "{{\n  \"version\": 1,\n  \"suspects\": [],\n  \"completeness\": {{\n    \"complete\": false,\n    \"reasons\": [\n      {{\n        \"kind\": \"incomplete-index\",\n        \"detail\": \"the index's last build or sync did not finish\"\n      }}\n    ]\n  }},\n  \"indexState\": [\n    {{\n      \"folder\": {folder},\n      \"revision\": null,\n      \"writes\": 0\n    }}\n  ]\n}}"
        )
    );
    assert!(!result.is_error);
}

#[test]
fn rit_one_fuzzy_low_confidence_edge_is_one_suspect() {
    let nodes = [
        node("caller", "run", "function", "typescript", "src/a.ts", 2),
        node("target", "computeTotal", "function", "typescript", "src/b.ts", 3),
    ];
    let edges = [edge(
        "caller",
        "target",
        json!({"resolvedBy": "fuzzy", "confidence": 0.5, "refName": "computeTotal"}),
        7,
    )];
    let root = FakeProject::seeded("/suspects", &StoreBatch {
        nodes: &nodes, edges: &edges, ..Default::default()
    }, 0, false).unwrap();
    let result = answer(&root, json!({}));
    assert_eq!(
        result.content[0].text,
        "1 suspect targets (1 call edges)\n\
        1. [score 1] Q::computeTotal  src/b.ts:3  1 call(s)  low-confidence  defs=1\n    \
        run  src/a.ts:7  computeTotal  fuzzy 0.5\n\n\
        May be missing edges: the index's last build or sync did not finish\nIndex: no revision write 0"
    );
    assert!(!result.is_error);
}

#[test]
fn checked_arguments_select_the_report_and_propagate_read_errors() {
    use tool_suspects_handler::handlers::suspects::{run_suspects, SuspectsArgs, SuspectsFormat};
    let mut reads = project_fake::Observed::default();
    let context = resolve_context_memory::MemoryContext::default();
    let mut args = SuspectsArgs {
        project_path: None, limit: Some(u64::MAX), max_edges_per_target: u64::MAX,
        format: SuspectsFormat::Text,
    };
    let (rows, text) = run_suspects(&reads, &context, &args).unwrap();
    assert!(rows.is_empty());
    assert_eq!(text, "No suspect call edges.");
    args.limit = None;
    args.max_edges_per_target = 0;
    args.format = SuspectsFormat::Json;
    let (_, text) = run_suspects(&reads, &context, &args).unwrap();
    assert_eq!(serde_json::from_str::<Value>(&text).unwrap(), json!({"version":1, "suspects":[]}));
    reads.fail_edges = true;
    assert!(matches!(run_suspects(&reads, &context, &args),
        Err(graph_data::GraphError::Backend(message)) if message == "edge-error"));
}
