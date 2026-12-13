use crate::build_explore_miss::build_explore_miss;
use search::search::js_length;
use serde_json::{Map, Value};
use server_core::projects::ProjectHandle;
use tool_explore_budget::ExploreAnswer;
use tool_explore_diagnostics::ExploreDiagnostics;
use tool_explore_gather::ExploreGather;
use tool_explore_session::ExploreEmission;
use tool_support_focus::nothing_in_focus_text;
use tool_support_project::IndexedProject;

pub fn build_explore_empty_answer(
    project: &IndexedProject,
    gather: &ExploreGather,
    args: &Map<String, Value>,
    prefixes: Option<&[String]>,
    diag: &mut Option<ExploreDiagnostics>,
) -> Result<ExploreAnswer, String> {
    let text = if gather.focus_dropped {
        nothing_in_focus_text(args, prefixes.unwrap_or(&[]))
    } else {
        build_explore_miss(project, gather)?
    };
    if let Some(error) = project.graph().take_error() {
        return Err(error.to_string());
    }
    let diagnostics = diag.take().map(|mut d| {
        let report = d.finish_empty(if gather.focus_dropped {
            "no results inside session focus"
        } else {
            "no relevant code found — empty subgraph"
        });
        (d, report)
    });
    Ok(ExploreAnswer {
        section_paths: Vec::new(),
        diagnostics,
        emission: ExploreEmission {
            project_root: project.root().to_string_lossy().into_owned(),
            query: gather.query.clone(),
            files: Vec::new(),
            source_bytes: 0,
            response_bytes: u64::try_from(js_length(&text)).map_err(|e| e.to_string())?,
        },
        text,
    })
}
