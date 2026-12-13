//! `impact_parts`: the parts of a `impact` text answer, read in one state.

use std::collections::HashSet;

use serde_json::{Map, Value};

use ::graph::graph::traversal::Subgraph;
use ::server_core::projects::ProjectHandle;
use ::shared::Node;
use ::tool_support::folder::is_outside_folder;
use ::tool_support::handlers::focus::focus_prefixes_of_call;
use ::tool_support::handlers::symbols::file_filter_note;
use ::tool_support::handlers::symbols::line_suffix;
use ::tool_support::handlers::tool_failure;
use ::tool_support::handlers::OneStateAnswer;
use ::tool_support::project::IndexedProject;

use super::format_focused_impact;
use super::impact_lookup::ImpactLookup;
use super::look_up_impact::look_up_impact;
use super::uncertain_entries;

/// The fork's `handleImpact` answer for `symbol`, as `handle_impact` runs it inside one state of the index, over the
/// definitions and radii `look_up_impact` reads (`depth` and `file` as it reads them). Each definition's impact
/// radius merges over its same-file overloads, each node once in the order first met. One definition is one report,
/// ending with the aggregation note unless `file` narrowed it; several get a report each under the fork's heading.
/// The full-repo radius is partitioned by session focus only after traversal; a report with no symbol inside the
/// focus is headed `No impact found in the index for "X"`. An entry that the group's radii reach only through
/// uncertain edges (`uncertain_entries`) carries `[reached only through uncertain edges]` (SPEC-codegraph-server rule
/// 49). A found symbol's `body` is the reports, trimmed of trailing newlines, with the lookup's completeness
/// (`impact_completeness`, rules 45-47) and used files. A symbol not found is the `tail`
/// `No symbol "X" found in the index` with its note, with `not_found_completeness` and no used files. A failed
/// read is `Failed` (`tool_failure`), with no further text.
pub(crate) fn impact_parts(project: &IndexedProject, args: &Map<String, Value>, symbol: &str) -> OneStateAnswer {
    let prefixes = focus_prefixes_of_call(project, args, false);
    let (file, note, grouped, radii, completeness, used) = match look_up_impact(project, args, symbol) {
        Err(err) => return OneStateAnswer::Failed(tool_failure(&err.to_string())),
        Ok(ImpactLookup::NotFound { note, completeness, .. }) => {
            let tail = format!("No symbol \"{symbol}\" found in the index{note}");
            return OneStateAnswer::Answer { body: String::new(), tail, completeness: Some(completeness), used: Vec::new() };
        }
        Ok(ImpactLookup::Found { file, note, grouped, radii, completeness, used, .. }) => {
            (file, note, grouped, radii, completeness, used)
        }
    };
    let outside = grouped.filtered_out && file.is_some_and(|f| is_outside_folder(ProjectHandle::root(project), f));
    let filter_note = file_filter_note(symbol, file, grouped.filtered_out, outside);
    let mut first = 0;
    let mut report = |label: &str, group: &[Node]| {
        let own = &radii[first..first + group.len()];
        first += group.len();
        format_focused_impact(label, &merged(own), prefixes.as_deref(), &uncertain_entries(own))
    };
    let text = if let [group] = grouped.groups.as_slice() {
        let narrowed = file.is_some_and(|f| !f.is_empty()) && !grouped.filtered_out;
        let note = if narrowed { "" } else { note.as_str() };
        format!("{}{note}{filter_note}", report(symbol, group))
    } else {
        let mut sections = vec![format!(
            "**Impact of {symbol} — {} distinct definitions (each with its own blast radius; narrow with `file`)**",
            grouped.groups.len()
        )];
        for group in &grouped.groups {
            let head = &group[0];
            let label = format!("{} ({}{})", head.qualified_name, head.file_path, line_suffix(head.start_line));
            sections.push(String::new());
            sections.push(report(&label, group));
        }
        format!("{}{filter_note}", sections.join("\n"))
    };
    OneStateAnswer::Answer {
        body: text.trim_end_matches('\n').to_string(),
        tail: String::new(),
        completeness: Some(completeness),
        used,
    }
}

/// The nodes of a group's `radii`, each once, in the order first met.
fn merged(radii: &[Subgraph]) -> Vec<Node> {
    let mut seen = HashSet::new();
    radii.iter().flat_map(Subgraph::nodes).filter(|hit| seen.insert(hit.id.clone())).cloned().collect()
}
