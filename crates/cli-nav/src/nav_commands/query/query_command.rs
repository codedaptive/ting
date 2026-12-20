use super::super::graph::state_members;
use super::super::support::NavArgs;
use super::{cut_query_results, print_query_json, print_query_text, query_limit, rank_query_results};
use ::cli_support::Glyphs;
use ::graph::graph::symbol_lookup::SymbolLookupHost;
use ::search::search::query::parse_query;
use ::search::search::rank::SearchResult;
use ::server_core::projects::ProjectHandle;
use ::shared::{FileRecord, NodeKind};
use ::store::StateRead;
use ::tool_support::completeness::{
    stale_files, state_completeness_waiting, unsettled_json_waiting, unsettled_text_waiting, used_records,
};
use ::tool_support::project::IndexedProject;
use std::io::Write;

type Hits = (Vec<SearchResult>, bool, Vec<FileRecord>);

pub(crate) fn query_command(
    project: &IndexedProject,
    args: &NavArgs,
    glyphs: &Glyphs,
    files: &mut Vec<String>,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<i32, String> {
    let search = args.positionals.first().map_or("", String::as_str);
    let limit = query_limit(args);
    let kinds = match args
        .options
        .get("--kind")
        .filter(|kind| !kind.is_empty())
        .map(|kind| kind.parse::<NodeKind>())
    {
        Some(Ok(kind)) => Some(vec![kind]),
        Some(Err(_)) if parse_query(search).kinds.is_empty() => None,
        _ => Some(Vec::new()),
    };
    let json = args.options.contains_key("--json");
    let read = project
        .read_state(|p| Ok(search_hits(p, search, kinds.as_deref(), limit)))
        .map_err(|error| error.to_string())?;
    let ((results, truncated, used), states) = match read {
        StateRead::Read { value, states } => (value?, states),
        StateRead::Unsettled { states } => {
            let waiting = project.waiting_references(&states);
            let text = if json {
                unsettled_json_waiting(&states, waiting)
            } else {
                unsettled_text_waiting(&states, waiting)
            };
            writeln!(out, "{text}").map_err(|error| error.to_string())?;
            return Ok(0);
        }
    };
    let stale = stale_files(project.root(), &used);
    let members = state_members(
        state_completeness_waiting(&states, project.waiting_references(&states)).as_ref(),
        &states, &stale,
    );
    if json {
        print_query_json(&results, members, truncated, limit, out, err)
    } else {
        print_query_text(search, &results, truncated.then_some(limit), members, glyphs, out)
    }
    .map_err(|error| error.to_string())?;
    files.extend(results.into_iter().map(|hit| hit.node.file_path));
    Ok(0)
}

fn search_hits(
    project: &IndexedProject,
    search: &str,
    kinds: Option<&[NodeKind]>,
    limit: f64,
) -> Result<Hits, String> {
    let results = match kinds {
        Some(kinds) => project.search_nodes_js_limit(search, kinds, limit + 1.0)?,
        None => Vec::new(),
    };
    let paths: Vec<String> = results.iter().map(|hit| hit.node.file_path.clone()).collect();
    let (results, truncated) = cut_query_results(
        rank_query_results(results, &*project.generated_file_predicate(&paths)),
        limit,
    );
    let used = used_records(project, results.iter().map(|hit| hit.node.file_path.as_str()));
    Ok((results, truncated, used))
}
