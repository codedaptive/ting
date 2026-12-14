//! The names a not-found answer suggests (`codegraph.ts:366-367,2770` at `4fdda779`).


use tool_protocol::ProjectHandle;
/// The names of the search's top five hits for `symbol`, in its order. A command that reads in one
/// state of the index runs it inside that read (SPEC-ting-server rule 54). A failed search is
/// returned for the command to report.
pub fn suggested_names(
    project: &dyn ProjectHandle,
    symbol: &str,
) -> Result<Vec<String>, String> {
    Ok(project.search().search_nodes(symbol, &[], 5)?.into_iter().map(|hit| hit.node.name).collect())
}
