//! `neighbour_parts`: the parts of a `callers` or `callees` answer, read in one state.

use crate::neighbour_sections::neighbour_sections;
use crate::neighbour_side::NeighbourSide;
use crate::single_definition_listing::single_definition_listing;
use crate::unlinked_suffix;
use ::shared::{Edge, Node};
use graph::graph::symbol_lookup::group_definitions;
use serde_json::{Map, Value};
use server_core::projects::ProjectHandle;
use tool_support_answers::OneStateAnswer;
use tool_support_arguments::{clamped_number, tool_failure};
use tool_support_completeness::{callers_completeness, not_found_completeness};
use tool_support_focus::focus_prefixes_of_call;
use tool_support_folder::is_outside_folder;
use tool_support_lookup::file_filter_note::file_filter_note;
use tool_support_lookup::find_all_symbols::find_all_symbols;
use tool_support_project::IndexedProject;
use tool_support_state::used_records;

/// The fork's callers/callees answer for `symbol` (src/mcp/tools.ts, 4fdda779), as `neighbour_answer_noting` runs it inside
/// one state of the index. Optional definition `file`, limit default 20 clamped to 1..=100. Slices use its integer
/// part; notices retain the numeric value. Callers show call sites then partition by focus; callees show declarations
/// and ignore focus. Both mark recursion. One definition gets `single_definition_listing`, several a section each
/// (`neighbour_sections`); the unlinked-callers note is `unlinked_suffix`. A lookup or
/// traversal failure is `Failed` (`tool_failure`), with no further text. The answer's `body` is the listing, which
/// may be cut; its `tail` is kept whole: the single empty answer (`No callers found in the index for "X"`) or
/// `No symbol "X" found in the index` with their notes, and, on a callers answer that prints no callers for a
/// definition (that single answer or a section's `- (no callers found in the index)`), the unlinked-callers note when
/// failed references carry the definitions' name. Completeness (SPEC-codegraph-server rules 45-47): a callers answer
/// for a found symbol carries `callers_completeness` over the callers it prints, a callers answer for a symbol not
/// found carries `not_found_completeness`, and callees carry none of their own. Used files (rule 53): a found symbol's answer
/// carries the records (`used_records`) of the definitions' files then the shown neighbours' files; a symbol not
/// found uses no files. Shown files go into `files` (`neighbour_answer_noting` keeps the printed ones for the tokens-saved baseline, rule 25), in the order the answer
/// shows them: with one definition the files of the neighbours it prints (the definition is not shown); with several,
/// per section the definition's file then its printed neighbours' files (`neighbour_sections`); none for a symbol not
/// found.
pub(crate) fn neighbour_parts(
    project: &IndexedProject,
    args: &Map<String, Value>,
    side: NeighbourSide,
    symbol: &str,
    files: &mut Vec<String>,
) -> OneStateAnswer {
    let limit = clamped_number(args, "limit", 20.0, 1.0, 100.0);
    let file = args.get("file").and_then(Value::as_str);
    let prefixes =
        if side == NeighbourSide::Callers { focus_prefixes_of_call(project, args, false) } else { None };
    let matches = find_all_symbols(project, symbol);
    if let Some(err) = project.graph().take_error() {
        return OneStateAnswer::Failed(tool_failure(&err.to_string()));
    }
    if matches.nodes.is_empty() {
        let tail = format!("No symbol \"{symbol}\" found in the index{}", matches.note);
        let completeness = match side {
            NeighbourSide::Callers => match not_found_completeness(project, symbol) {
                Ok(judged) => Some(judged),
                Err(error) => return OneStateAnswer::Failed(tool_failure(&error.to_string())),
            },
            NeighbourSide::Callees => None,
        };
        return OneStateAnswer::Answer { body: String::new(), tail, completeness, used: Vec::new() };
    }
    let grouped = group_definitions(&matches.nodes, file);
    let outside = grouped.filtered_out && file.is_some_and(|f| is_outside_folder(ProjectHandle::root(project), f));
    let filter_note = file_filter_note(symbol, file, grouped.filtered_out, outside);
    let mut shown: (Vec<Node>, Vec<Edge>) = (Vec::new(), Vec::new());
    let (body, tail, cut_short) = if let [group] = grouped.groups.as_slice() {
        let narrowed = file.is_some_and(|f| !f.is_empty()) && !grouped.filtered_out;
        let listing = single_definition_listing(
            project,
            side,
            symbol,
            group,
            &matches,
            narrowed,
            &filter_note,
            prefixes.as_deref(),
            limit,
            &mut shown,
        );
        files.extend(shown.0.iter().map(|node| node.file_path.clone()));
        listing
    } else {
        let (sections, bare, cut_short) = neighbour_sections(
            project,
            side,
            symbol,
            &grouped.groups,
            prefixes.as_deref(),
            limit,
            &mut shown,
            files,
        );
        (format!("{sections}{filter_note}"), unlinked_suffix(project, side, bare, &matches.nodes), cut_short)
    };
    let definitions: Vec<&Node> = grouped.groups.iter().flatten().collect();
    let completeness = (side == NeighbourSide::Callers).then(|| {
        callers_completeness(project, definitions.iter().copied(), &shown.0, &shown.1, cut_short.then_some(limit))
    });
    let used =
        used_records(project, definitions.iter().copied().chain(&shown.0).map(|node| node.file_path.as_str()));
    if let Some(err) = project.graph().take_error() {
        return OneStateAnswer::Failed(tool_failure(&err.to_string()));
    }
    OneStateAnswer::Answer { body, tail, completeness, used }
}
