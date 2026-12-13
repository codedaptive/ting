//! `prepare_run`: a run's added symbols with their details, containers and uses loaded (fork orphans.ts
//! `findOrphans`, the setup before "classify").

use super::load_containers::load_containers;
use super::load_uses::load_uses;
use super::run_state::RunState;
use super::with_details::with_details;
use tool_orphans_model::OrphanNode;
use store::StoreError;
use tool_support::queries_shared::BlastNode;

/// `raw` as `OrphanNode`s (`with_details`), in order. Marks `rust` and then `swift` as parsed languages when one of
/// them has a symbol, then loads the symbols' containing types and their uses into `st`.
pub fn prepare_run(st: &mut RunState<'_>, raw: &[BlastNode]) -> Result<Vec<OrphanNode>, StoreError> {
    let added = with_details(st, raw)?;
    for language in ["rust", "swift"] {
        if added.iter().any(|s| s.language == language) {
            st.parsed_languages.push(language.to_string());
        }
    }
    load_containers(st, &added)?;
    load_uses(st, &added)?;
    Ok(added)
}
