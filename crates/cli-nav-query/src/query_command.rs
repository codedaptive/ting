//! Symbol search through the project's search and generated-file APIs, read in one state of the index.

use cli_nav_answers::state_members;
use cli_nav_support::NavArgs;
use super::cut_query_results::cut_query_results;
use super::print_query_json::print_query_json;
use super::print_query_text::print_query_text;
use super::query_limit::query_limit;
use super::rank_query_results::rank_query_results;
use ::cli_support::Glyphs;
use ::graph::graph::symbol_lookup::SymbolLookupHost;
use ::search::search::query::parse_query;
use ::search::search::rank::SearchResult;
use ::server_core::projects::ProjectHandle;
use ::shared::{FileRecord, NodeKind};
use ::store::StateRead;
use ::tool_support::completeness::{
    stale_files, state_completeness, unsettled_json, unsettled_text, used_records,
};
use ::tool_support::project::IndexedProject;
use std::io::Write;

/// What one try of the search read: the hits kept, whether the limit cut any, and the records of their files.
type Hits = (Vec<SearchResult>, bool, Vec<FileRecord>);

/// Searches, stably down-ranks generated files and cuts to the limit, all in one state of the index
/// (`IndexedProject::read_state`; SPEC-ting-server rule 54), then prints the chosen format. The text answer ends
/// with the state members (`state_members`, SPEC-ting-server rules 53 and 56): `completeness` holding
/// `incomplete-index` alone from an unfinished or unrecorded index (`state_completeness`), the hits' files that
/// differ on disk (`stale_files`) and that state, as lines (`print_query_text`) or after the fork's array in one object
/// under `--json` (`print_query_json`). A read that never settled is `unsettled_text` (`unsettled_json` under `--json`), status 0. A
/// failed search or a store error the read met is `Err`.
pub fn query_command(
    project: &IndexedProject,
    args: &NavArgs,
    glyphs: &Glyphs,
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
        // An empty kind slice means all kinds to tools, not an unknown kind.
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
            let text = if json { unsettled_json(&states) } else { unsettled_text(&states) };
            writeln!(out, "{text}").map_err(|error| error.to_string())?;
            return Ok(0);
        }
    };
    let stale = stale_files(project.root(), &used);
    let members = state_members(state_completeness(&states).as_ref(), &states, &stale);
    if json {
        print_query_json(&results, members, truncated, limit, out, err)
    } else {
        print_query_text(search, &results, truncated.then_some(limit), members, glyphs, out)
    }
    .map(|()| 0)
    .map_err(|error| error.to_string())
}

/// One try of the read: the search for `kinds` (none for a `--kind` that names no kind) to `limit` + 1 hits, ranked
/// with generated files last and cut to `limit`, and the records of the kept hits' files (`used_records`).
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
