//! `facts_answer`: C3's verdict for a function whose inline facts were read, with its call sites (server spec rules
//! 57 and 64).
//!
//! It reads the index and files on disk, so it has no unit test: crates/tessera/tests/tools/xiu_inline_check.rs
//! (`zit_xiu_inline_check_rust`, `zit_xiu_inline_check_side_effect`, `zit_xiu_inline_check_stale_call_site` and
//! the rest) proves it.

use super::call_sites::call_sites;
use super::inline_verdict;
use tool_orphans_verdict::reason_word;
use tool_orphans_io::{search_project, ProjectIo};
use tool_orphans_references::references::{find_references, Place};
use tool_orphans_store::orphans_store_over;
use ::extract::{InlineBody, InlineReason};
use ::graph::disk::path_within_root;
use ::server_core::projects::ProjectHandle;
use ::shared::Node;
use ::tool_support::completeness::{nodes_completeness, used_records};
use ::tool_support::handlers::xiu::{file_stale, files_json};
use ::tool_support::handlers::{tool_failure, OneStateAnswer};
use ::tool_support::project::IndexedProject;
use serde_json::{json, Value};
use std::collections::HashSet;

/// `{"id", "inlinable": true, "body", "params", "call_sites", "files"}` when `inline_verdict` gives no reason, else
/// `{"id", "inlinable": false, "reason", "call_sites", "files"}`. `reasons` and `body` are `target`'s inline facts.
/// The call sites are `find_references`' `use` places from `calls` edges, in its order, save those in a file still
/// stale on disk (`file_stale`), each written by `site_json` with `side_effects` from `call_sites`; any one with side
/// effects is reason 5.
/// `files` names the target's file and every call site's file, a stale one included. Its completeness is
/// `nodes_completeness` of the target with the kept name-only call sites counted, and `used` holds those files'
/// records. A failed store read is the `tool_failure` answer.
pub(super) fn facts_answer(
    project: &IndexedProject,
    target: &Node,
    id: &str,
    reasons: &[InlineReason],
    body: Option<InlineBody>,
) -> OneStateAnswer {
    let search = |pattern: &str, max_hits: usize| search_project(project, pattern, max_hits);
    let io = ProjectIo { root: project.root(), search: &search };
    let places = match find_references(&orphans_store_over(project.graph().store()), &io, &target.id) {
        Ok(places) => places,
        Err(error) => return OneStateAnswer::Failed(tool_failure(&error.to_string())),
    };
    let calls: Vec<&Place> = places.iter().filter(|place| place.kind == "use" && place.call).collect();
    let mut paths: Vec<&str> = vec![target.file_path.as_str()];
    paths.extend(calls.iter().map(|place| place.file.as_str()));
    let stale: HashSet<&str> = paths
        .iter()
        .copied()
        .filter(|file| path_within_root(project.root(), file).is_some_and(|path| file_stale(project, file, &path)))
        .collect();
    let kept: Vec<&Place> = calls.into_iter().filter(|place| !stale.contains(place.file.as_str())).collect();
    let sites = call_sites(project, &kept);
    let words: Vec<&'static str> = reasons.iter().copied().map(reason_word).collect();
    let verdict = inline_verdict(&words, sites.iter().any(|(_, side_effects)| *side_effects));
    let sites_json: Vec<Value> = sites.iter().map(|(place, side_effects)| site_json(place, *side_effects)).collect();
    let files = files_json(project, &paths);
    let answer = match (verdict, body) {
        (None, Some(inline)) => json!({
            "id": id,
            "inlinable": true,
            "body": inline.body,
            "params": inline
                .params
                .iter()
                .map(|param| json!({"name": param.name, "text": param.text}))
                .collect::<Vec<Value>>(),
            "call_sites": sites_json,
            "files": files,
        }),
        // inline_facts gives a body whenever reason 6 is absent, so a missing body comes with a reason; reason 6
        // stands in for it should the two ever disagree.
        (verdict, _) => json!({
            "id": id,
            "inlinable": false,
            "reason": verdict.unwrap_or("not-single-statement"),
            "call_sites": sites_json,
            "files": files,
        }),
    };
    let name_only = kept.iter().filter(|place| place.name_only).count();
    OneStateAnswer::Answer {
        body: serde_json::to_string_pretty(&answer).unwrap_or_default(),
        tail: String::new(),
        completeness: Some(nodes_completeness(project, [target], name_only, None)),
        used: used_records(project, paths),
    }
}

/// One call site as rule 64 writes it: rule 59's place fields (`file`, `line`, `col`, `end_col`, `kind`, `verified`),
/// then `side_effects`.
fn site_json(place: &Place, side_effects: bool) -> Value {
    json!({
        "file": place.file,
        "line": place.line,
        "col": place.col,
        "end_col": place.end_col,
        "kind": place.kind,
        "verified": place.verified,
        "side_effects": side_effects,
    })
}
