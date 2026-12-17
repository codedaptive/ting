//! `test_name_places`: the tests named after the symbol that hold one of its places (server spec rule 59,
//! `test-name`).
//!
//! It reads the run's index and files, so it has no unit test: `zit_xiu_references_rust` and
//! `zit_xiu_references_python` (crates/tessera/tests/tools/xiu_references.rs) prove it.

use tool_orphans_rules::is_test;
use tool_orphans_graph::MEMBER_KINDS;
use tool_orphans_graph::RunState;
use super::declared_name::declared_name;
use super::word_in_name::word_in_name;
use super::Place;
use graph_data::GraphError;

/// For `place`, a verified place of a symbol named `name`: one `test-name` place, verified, per function or method
/// whose lines hold the place, that `is_test` calls a test (rule 58) and whose own name holds `name` as a whole word
/// (`word_in_name`). The span is `name` inside the test's name where its declaration writes it (`declared_name`).
pub(super) fn test_name_places(st: &mut RunState<'_>, place: &Place, name: &str) -> Result<Vec<Place>, GraphError> {
    let mut raw = st.store.symbols_overlapping(&place.file, place.line, place.line)?;
    raw.retain(|n| MEMBER_KINDS.contains(&n.kind.as_str()) && word_in_name(&n.name, name).is_some());
    let mut places = Vec::new();
    let ids: Vec<_> = raw.into_iter().map(|n| n.id).collect();
    for test in tool_orphans_graph::cached_nodes(st, &ids)? {
        if !is_test(st, &test)? {
            continue;
        }
        let (Some((line, col, _)), Some((start, end))) = (declared_name(st, &test), word_in_name(&test.name, name)) else {
            continue;
        };
        places.push(Place {
            file: test.path.clone(),
            line,
            col: col + start,
            end_col: col + end,
            kind: "test-name",
            verified: true,
            name_only: false,
            call: false,
        });
    }
    Ok(places)
}
