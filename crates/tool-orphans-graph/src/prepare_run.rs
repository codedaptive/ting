//! `prepare_run`: a run's added symbols with their details, containers and uses loaded (fork orphans.ts
//! `findOrphans`, the setup before "classify").

use super::load_containers::load_containers;
use super::load_uses::load_uses;
use super::run_state::RunState;
use tool_orphans_model::OrphanNode;
use graph_data::GraphError;

/// Cache the supplied declarations in order. Mark `rust` and then `swift` as parsed languages when one of
/// them has a symbol, then load the symbols' containing types and their uses into `st`.
pub fn prepare_run(st: &mut RunState<'_>, added: Vec<OrphanNode>) -> Result<Vec<OrphanNode>, GraphError> {
    for node in &added {
        st.nodes.entry(node.id.clone()).or_insert_with(|| node.clone());
    }
    for language in ["rust", "swift"] {
        if added.iter().any(|s| s.language == language) {
            st.parsed_languages.push(language.to_string());
        }
    }
    load_containers(st, &added)?;
    load_uses(st, &added)?;
    Ok(added)
}
