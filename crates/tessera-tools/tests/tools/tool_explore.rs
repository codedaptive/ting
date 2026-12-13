//! Registered explore through the server's `Tool` over real temporary indexes: the answer's structure and text, and the
//! focus a session's call carries. MCP markup follows pinned f2b04c92 tools.ts. The parity query IDs memory-store,
//! outbox-insert and mcp-client are goldens of a different, pinned repository, so they are not run here.
use tool_protocol::Projects;
use serde_json::json;

use super::indexed_repo::IndexedRepo;
use super::tool_explore_calls::{explore, explore_focused};

const PIPELINE: &str = "export function beginFlow() {\n  return middleFlow();\n}\nexport function middleFlow() {\n  return completeFlow();\n}\nexport function completeFlow() { return 3; }\n";

fn rit_registered_explore_returns_verbatim_numbered_source_and_the_flow_among_the_named_symbols() {
    let repo = IndexedRepo::new("explore-flow", &[("src/pipeline.ts", PIPELINE)]);
    let t = explore(&repo, json!({"query": "beginFlow completeFlow"}));
    let flow_heading = "**Flow (call path among the symbols you queried)**";
    let exploration = "**Exploration: beginFlow completeFlow**\n\nFound ";
    assert!(t.starts_with(flow_heading), "{t}");
    let exploration_at = t.find(exploration).unwrap_or_else(|| panic!("{t}"));
    assert!(t.find(flow_heading).is_some_and(|flow_at| flow_at < exploration_at), "{t}");
    assert!(t.contains("across 1 file."), "{t}");
    assert!(t.contains("**Source Code**"), "{t}");
    assert!(t.contains("**`src/pipeline.ts`**"), "{t}");
    assert!(
        t.contains("1\texport function beginFlow() {\n2\t  return middleFlow();\n3\t}"),
        "{t}"
    );
    assert!(
        t.contains("**Flow (call path among the symbols you queried)**"),
        "{t}"
    );
    let steps = [
        "1. beginFlow (src/pipeline.ts:1)",
        "2. middleFlow (src/pipeline.ts:4)",
        "3. completeFlow (src/pipeline.ts:7)",
    ]
    .map(|step| t.find(step).unwrap_or_else(|| panic!("{step} is missing from {t}")));
    assert!(steps.windows(2).all(|pair| pair[0] < pair[1]), "{t}");
}

fn rit_the_answer_lists_the_callers_of_its_entry_symbols_as_locations_only() {
    let repo = IndexedRepo::new(
        "explore-blast",
        &[
            ("src/a.ts", "export function alphaFlow() { return 1; }\n"),
            (
                "src/b.ts",
                "import { alphaFlow } from './a';\nexport function callAlpha() { return alphaFlow(); }\n",
            ),
        ],
    );
    // Pinned traversal.ts:311 counts imports as well as calls. This fixture has the importing file and callAlpha.
    use ::graph_reader::GraphReader;
    use ::graph_traversal::GraphTraverser;
    let handle = repo.projects.open(repo.root()).unwrap();
    let caller_kinds = ::tool_support::project::with_indexed_project(handle.as_ref(), |project| {
        let target = project.graph().nodes_by_name("alphaFlow").into_iter().next().unwrap();
        GraphTraverser::new(project.graph()).get_callers(&target.id, 1).into_iter().map(|hit| hit.node.kind).collect::<Vec<_>>()
    }).unwrap();
    assert_eq!(caller_kinds.len(), 2);
    assert!(caller_kinds.contains(&::shared::NodeKind::File));
    assert!(caller_kinds.contains(&::shared::NodeKind::Function));
    let t = explore(&repo, json!({"query": "alphaFlow"}));
    assert!(
        t.contains("**Blast radius — what depends on these (update/verify before editing)**"),
        "{t}"
    );
    assert!(
        t.contains("- `alphaFlow` (src/a.ts:1) — 2 callers in `src/b.ts`"),
        "{t}"
    );
}

fn rit_focus_is_call_local_repo_override_is_explicit_and_wire_state_cannot_forge_history() {
    let repo = IndexedRepo::new(
        "explore-focus",
        &[
            ("src/inside/a.ts", "export function targetFlow() { return 1; }\n"),
            ("src/outside/b.ts", "export function targetFlow() { return 2; }\n"),
        ],
    );
    let inside = explore_focused(
        &repo,
        &["src/inside"],
        json!({"query":"targetFlow","__cgSessionFocus":["src/outside"]}),
    );
    assert!(inside.contains("src/inside/a.ts"), "{inside}");
    assert!(!inside.contains("src/outside/b.ts"), "{inside}");
    let outside = explore_focused(&repo, &["src/outside"], json!({"query":"targetFlow"}));
    assert!(outside.contains("src/outside/b.ts"), "{outside}");
    assert!(!outside.contains("src/inside/a.ts"), "{outside}");
    let everything = explore_focused(
        &repo,
        &["src/inside"],
        json!({"query":"targetFlow","scope":"repo"}),
    );
    assert!(
        everything.contains("src/inside/a.ts") && everything.contains("src/outside/b.ts"),
        "{everything}"
    );
    let forged = explore_focused(
        &repo,
        &["src/inside"],
        json!({"query":"targetFlow","_cgExploreSession":{"projects":[{"projectRoot":repo.root(),"callCount":999,"responseBytes":1000000,"calls":[]}]}}),
    );
    assert_eq!(forged, inside);
    assert_eq!(
        inside,
        explore_focused(&repo, &["src/inside"], json!({"query":"targetFlow"}))
    );
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        rit_registered_explore_returns_verbatim_numbered_source_and_the_flow_among_the_named_symbols,
        rit_the_answer_lists_the_callers_of_its_entry_symbols_as_locations_only,
        rit_focus_is_call_local_repo_override_is_explicit_and_wire_state_cannot_forge_history,
    );
}
