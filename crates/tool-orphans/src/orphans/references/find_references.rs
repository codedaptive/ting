//! `find_references`: every place where a symbol's own name is written (server spec rule 59), over orphans' seams.
//!
//! It reads the index and the files through a run, and its rules are those of its parts, so it has no unit test of
//! its own: `zit_xiu_references_rust`, `zit_xiu_references_python` and `zit_xiu_references_stale_file_omits_places`
//! (crates/ccting/tests/tools/xiu_references.rs) prove it.

use super::super::file_lines::file_lines;
use super::super::prepare_run::prepare_run;
use super::super::run_state::RunState;
use super::super::{IncomingUse, OrphansIo, OrphansStore};
use super::binds_alias::binds_alias;
use super::declared_name::declared_name;
use super::test_name_places::test_name_places;
use super::use_places::use_places;
use super::Place;
use std::collections::{BTreeMap, HashSet};
use store::StoreError;

/// The places of the node `target_id`, ordered by file, line and column (a pick: the spec gives no order); none when
/// the index does not hold it.
/// - `definition`: its name in its declaration (`declared_name`), verified.
/// - `import` and `use`: the places of every edge into it that `prepare_run` loads (all but `contains` and
///   `exports`; uses from inside its own lines too, so a recursive call is a place), by `use_places`.
/// - `test-name`: per verified place, the tests named after it that hold it (`test_name_places`).
///
/// Two places at one position are one: it is verified, name-only, or a call, when either is; its kind is the first found.
pub fn find_references(
    store: &dyn OrphansStore,
    io: &dyn OrphansIo,
    target_id: &str,
) -> Result<Vec<Place>, StoreError> {
    let mut st = RunState::new(store, io);
    let raw = store.nodes_by_ids(&[target_id.to_string()])?;
    let Some(target) = prepare_run(&mut st, &raw)?.pop() else {
        return Ok(Vec::new());
    };
    let uses = st.uses.get(&target.id).cloned().unwrap_or_default();
    let aliased = alias_files(&mut st, &uses, &target.name);
    let mut found: Vec<Place> = declared_name(&mut st, &target)
        .map(|(line, col, end_col)| Place {
            file: target.path.clone(),
            line,
            col,
            end_col,
            kind: "definition",
            verified: true,
            name_only: false,
            call: false,
        })
        .into_iter()
        .collect();
    for u in &uses {
        found.extend(use_places(&mut st, u, &target.name, aliased.contains(&u.source_path))?);
    }
    let mut tests = Vec::new();
    for place in found.iter().filter(|place| place.verified) {
        tests.extend(test_name_places(&mut st, place, &target.name)?);
    }
    let mut merged: BTreeMap<(String, u32, u32), Place> = BTreeMap::new();
    for place in found.into_iter().chain(tests) {
        let key = (place.file.clone(), place.line, place.col);
        merged
            .entry(key)
            .and_modify(|kept| {
                kept.verified |= place.verified;
                kept.name_only |= place.name_only;
                kept.call |= place.call;
            })
            .or_insert(place);
    }
    Ok(merged.into_values().collect())
}

/// The files whose `imports` edge into the symbol sits on a line that renames it (`binds_alias`).
fn alias_files(st: &mut RunState<'_>, uses: &[IncomingUse], name: &str) -> HashSet<String> {
    uses.iter()
        .filter(|u| u.kind == "imports")
        .filter(|u| {
            let line = u.recorded_line.and_then(|line| usize::try_from(line.checked_sub(1)?).ok());
            file_lines(st, &u.source_path)
                .zip(line)
                .is_some_and(|(lines, line)| lines.get(line).is_some_and(|text| binds_alias(text, name)))
        })
        .map(|u| u.source_path.clone())
        .collect()
}
