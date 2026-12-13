//! `split_report_by_focus`: a blast report split by the session focus.

use tool_blast_radius::{BlastReport, Impacted, Module, OutsideFocus};
use std::collections::BTreeSet;
use tool_support::handlers::focus::in_focus;

/// The fork's `splitReportByFocus` (focus.ts:41-54): the report for a session that has a focus, whose
/// membership rule is `prefixes` (the session's index-relative focus prefixes, read only through `in_focus`).
/// Call it only for a session with a focus; an unfocused one keeps its report as it is.
///
/// `None` means the focus holds the whole index: nothing is split, `modules` stays as it is and `outside_focus`
/// is empty. Otherwise `modules` keep the symbols whose path is in focus, `outside_focus` gets the others, each
/// grouped by the module they were in; a module left with no symbols is dropped from that side. `dirs` is the
/// focus as a sentence names it. `impacted`, `test_modules`, `areas`, `seeds` and `changed` are untouched, so
/// dependents in test-only directories stay in `test_modules` and are not in `count`.
///
/// `outside_focus` is always set, even with nothing outside, so a focused session's json answer always carries
/// it; the renderers print its section only when `count > 0`.
pub fn split_report_by_focus(
    report: BlastReport,
    prefixes: Option<&[String]>,
    dirs: &str,
) -> BlastReport {
    let Some(prefixes) = prefixes else {
        return BlastReport {
            outside_focus: Some(OutsideFocus {
                dirs: dirs.to_string(),
                count: 0,
                modules: Vec::new(),
            }),
            ..report
        };
    };
    let mut inside = Vec::new();
    let mut outside = Vec::new();
    let mut count = 0;
    for module in &report.modules {
        let (keep, rest): (Vec<Impacted>, Vec<Impacted>) = module
            .symbols
            .iter()
            .cloned()
            .partition(|s| in_focus(&s.node.path, Some(prefixes)));
        count += rest.len();
        if !keep.is_empty() {
            inside.push(module_of(module, keep));
        }
        if !rest.is_empty() {
            outside.push(module_of(module, rest));
        }
    }
    BlastReport {
        modules: inside,
        outside_focus: Some(OutsideFocus {
            dirs: dirs.to_string(),
            count,
            modules: outside,
        }),
        ..report
    }
}

/// `module` narrowed to `symbols`, in their order, with `files` recomputed from them, sorted as a module's own
/// `files` are, so a module that keeps all its symbols keeps its `files` too (focus.ts:22-24). `key` and `from`
/// stay as they were. `label` also stays, but it is the shallowest original symbol's name (`hub_label`), so a
/// side can head with a name from the other side.
fn module_of(module: &Module, symbols: Vec<Impacted>) -> Module {
    let files: BTreeSet<String> = symbols.iter().map(|s| s.node.path.clone()).collect();
    Module {
        label: module.label.clone(),
        key: module.key.clone(),
        files: files.into_iter().collect(),
        symbols,
        from: module.from.clone(),
    }
}
