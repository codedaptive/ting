//! `use_places`: the places one edge into the symbol gives (server spec rule 59, `import`, `use`, the span and when
//! the name cannot be pinned down).
//!
//! It reads the run's files and nodes, so it has no unit test: `zit_xiu_references_rust` and
//! `zit_xiu_references_python` (crates/tessera/tests/tools/xiu_references.rs) prove it.

use tool_orphans_graph::cached_nodes;
use tool_orphans_graph::file_lines;
use tool_orphans_graph::file_text;
use tool_orphans_graph::RunState;
use tool_orphans_rules::is_guess;
use tool_orphans_model::{IncomingUse};
use super::code_name_spans::code_name_spans;
use super::name_span::name_span;
use super::utf16_len::utf16_len;
use super::Place;
use graph_data::GraphError;

/// The places `u`, an edge into a symbol named `name`, gives: kind `import` for an `imports` edge, else `use`.
/// - On its recorded line: the name's span from the recorded column (0 when none), `verified` unless the edge is a
///   guess. An import whose binding the index recorded after the name (Python records `from m import b as c` at the
///   alias `c`) is read from the line's start.
/// - On a recorded line that does not hold the name: one place, not verified, at the recorded column and as long as
///   the name (a pick: the spec gives no span for it). A `use` in a file whose import of the symbol binds an alias
///   (`aliased`) gives none: the alias's own uses are not places.
/// - With no recorded line: every place the name is written in code inside the using symbol's lines, not verified.
pub(super) fn use_places(
    st: &mut RunState<'_>,
    u: &IncomingUse,
    name: &str,
    aliased: bool,
) -> Result<Vec<Place>, GraphError> {
    let kind = if u.kind == "imports" { "import" } else { "use" };
    let guess = is_guess(&u.kind, u.metadata.as_ref(), &u.source_path, &u.target_path);
    let place = |line, (col, end_col), verified| Place {
        file: u.source_path.clone(),
        line,
        col,
        end_col,
        kind,
        verified,
        name_only: guess && u.kind == "calls",
        call: u.kind == "calls",
    };
    let Some(line) = u.recorded_line else {
        let language = cached_nodes(st, std::slice::from_ref(&u.source))?.pop().map(|n| n.language).unwrap_or_default();
        let Some(text) = file_text(st, &u.source_path) else {
            return Ok(Vec::new());
        };
        let spans = code_name_spans(&text, &language, (u.source_start, u.source_end), name);
        return Ok(spans.into_iter().map(|(line, col, end_col)| place(line, (col, end_col), false)).collect());
    };
    let text = file_lines(st, &u.source_path)
        .and_then(|lines| lines.get(usize::try_from(line.checked_sub(1)?).ok()?).cloned())
        .unwrap_or_default();
    let from = u.column.unwrap_or(0);
    let span = name_span(&text, name, from).or_else(|| if kind == "import" { name_span(&text, name, 0) } else { None });
    Ok(match span {
        Some(span) => vec![place(line, span, !guess)],
        None if aliased && kind == "use" => Vec::new(),
        None => vec![place(line, (from, from + utf16_len(name)), false)],
    })
}
