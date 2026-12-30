//! `find_reach`: who reaches one symbol (server spec rule 60), by orphans' own rules.
//!
//! It reads the index through its seams, but its rules are orphans' rules already tested over the fakes, and what it
//! adds is how they combine on a real index. The integration tests `crates/ccting/tests/tools/xiu_reachable.rs` and
//! `crates/ccting/tests/tools/xiu_reachable_workspace.rs` prove it through `answer_reachable`.

use super::super::counted_uses::counted_uses;
use super::super::external_by_type::external_by_type;
use super::super::file_text::file_text;
use super::super::prepare_run::prepare_run;
use super::super::run_state::RunState;
use super::super::{OrphansIo, OrphansStore};
use super::crosses_unit::crosses_unit;
use super::no_caller_rules::no_caller_rules;
use super::reach_use_of::reach_use_of;
use super::{from_outside, FolderShape, Reach};
use store::StoreError;

/// The reach of the node `target_id`, its uses loaded as an orphans run loads an added symbol's (`prepare_run`).
/// `by` holds one entry per use orphans counts (`counted_uses`: not `contains` or `exports`, not from inside its own
/// lines; guesses counted), then what `no_caller_rules` adds. It is reached when `by` has an entry or one of those
/// rules applied. A use is not held when its file cannot be read through `io` under the root (a pick: how rule 60's
/// "a path the folder does not hold" is told). A use crosses a workspace unit when `crosses_unit` says so over
/// `unit_of` (a file's workspace unit, `None` for a file in none), the target's file against the `by` entries'.
/// `from_outside` judges with `shape`. A node the index does not hold has no uses and is not reached.
pub fn find_reach(
    store: &dyn OrphansStore,
    io: &dyn OrphansIo,
    unit_of: &dyn Fn(&str) -> Option<String>,
    target_id: &str,
    shape: &FolderShape,
) -> Result<Reach, StoreError> {
    let mut st = RunState::new(store, io);
    let raw = store.nodes_by_ids(&[target_id.to_string()])?;
    let added = prepare_run(&mut st, &raw)?;
    let mut by = Vec::new();
    let (mut ruled, mut runtime) = (false, false);
    if let Some(s) = added.first() {
        for u in counted_uses(&mut st, s) {
            by.push(reach_use_of(&mut st, &u)?);
        }
        let external = external_by_type(&mut st, &added)?;
        (ruled, runtime) = no_caller_rules(&mut st, s, &external, &mut by)?;
    }
    let mut not_held = false;
    for u in &by {
        not_held |= file_text(&mut st, &u.file).is_none();
    }
    let crosses = added.first().is_some_and(|s| crosses_unit(unit_of, &s.path, by.iter().map(|u| u.file.as_str())));
    Ok(Reach { reached: ruled || !by.is_empty(), from_outside: from_outside(shape, not_held, crosses, runtime), by })
}
