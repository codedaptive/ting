use super::*;
use tool_protocol::ToolResult;

pub(super) fn register(registry: &mut ToolRegistry) {
    registry.register(Box::new(ProjectTool {
        name: "refactor_candidates",
        definition: refactor_definition,
        answer: |project, args, _| {
            let graph = project.graph();
            let units = || {
                let ctx = resolve_base_store::StoreContext::with_sources(graph, project.root(), project.sources());
                let result = resolve_paths::units(graph, &ctx);
                if let Some(error) = ctx.errors.take() {
                    return Err(error.to_string());
                }
                let mut projection = result.map_err(|err| err.to_string())?;
                let root = project.root();
                let config = project.sources().load_scan_config(root);
                let overrides = Some(&config.overrides);
                let counts = tool_support_folder::stored_not_indexed_counts(graph, |key| graph.metadata(key), overrides)
                    .map_err(|err| err.to_string())?;
                let missing = counts.code + tool_support_folder::size_exceeded_not_indexed_count(graph, overrides, root, project.sources())
                    .map_err(|err| err.to_string())?;
                projection.data_files = counts.data;
                if missing > 0 {
                    projection.reasons.push(("not-indexed".into(), format!("{missing} files not in the index")));
                }
                let pending = graph.counts().map_err(|err| err.to_string())?.pending_references;
                let metadata = |key| graph.metadata(key).map_err(|err| err.to_string());
                let state = metadata(index_status::INDEX_STATE_KEY)?;
                if pending > 0 || metadata(graph_data::status::INDEX_INCOMPLETE_KEY)?.is_some()
                    || index_status::parse_index_state(state.as_deref()) == Some(index_status::IndexState::Indexing)
                {
                    let mut detail = "the last build or sync did not finish. A sync is finishing it".to_owned();
                    if pending > 0 {
                        detail.push_str(&format!(". {pending} references wait for resolution"));
                    }
                    projection.reasons.push(("incomplete-index".into(), detail));
                }
                Ok(projection)
            };
            let read = |projection| {
                resolve_paths::read(graph, projection, tool_support_edges::is_candidate_edge)
                    .map_err(|err| err.to_string())
            };
            match tool_refactor::answer(args, units, read) {
                Ok(data) => ToolResult::text(data.to_string()),
                Err(message) => {
                    let mut result = ToolResult::text(message);
                    result.is_error = true;
                    result
                }
            }
        },
        worktree_notice: false,
    }));
}

fn refactor_definition() -> serde_json::Value {
    serde_json::json!({
        "name":"refactor_candidates",
        "description":"Rank deep chains, interface bypasses, clones, misplaced functions and side-effect hubs.",
        "inputSchema":{"type":"object","required":["projectPath"],"properties":{
            "projectPath":tool_support_arguments::project_path_property(),
            "units":{"type":"array","items":{"type":"string","minLength":1}},
            "all":{"type":"boolean","default":false}
        }},
        "annotations":tool_support_arguments::read_only_annotations()
    })
}
