use super::super::cached_nodes::cached_nodes;
use super::super::file_lines::file_lines;
use super::super::file_text::file_text;
use super::super::run_state::RunState;
use super::super::{is_guess, IncomingUse};
use super::code_name_spans::code_name_spans;
use super::name_span::name_span;
use super::utf16_len::utf16_len;
use super::Place;
use shared::EdgeKind;
use store::StoreError;
use tool_support::queries_shared::is_type_use_edge;

pub(super) fn use_places(
    st: &mut RunState<'_>,
    u: &IncomingUse,
    name: &str,
    aliased: bool,
) -> Result<Vec<Place>, StoreError> {
    let kind = if u.kind == "imports" { "import" } else { "use" };
    let guess = is_guess(&u.kind, u.metadata.as_ref(), &u.source_path, &u.target_path);
    let name_only = guess
        && (u.kind == "calls" || u.kind.parse::<EdgeKind>().is_ok_and(|kind| is_type_use_edge(kind, u.metadata.as_ref())));
    let place = |line, (col, end_col), verified| Place {
        file: u.source_path.clone(),
        line,
        col,
        end_col,
        kind,
        verified,
        name_only,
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
