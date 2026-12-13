//! `read_references`: B1's answer for one found symbol, read in one state of the index (server spec rules 57 and 59).
//!
//! It reads the index and files on disk, so it has no unit test: crates/tessera/tests/tools/xiu_references.rs proves
//! it.

use tool_orphans_io::{search_project, ProjectIo};
use crate::references::{find_references, Place};
use tool_orphans_store::orphans_store_over;
use ::graph::disk::path_within_root;
use ::server_core::projects::ProjectHandle;
use ::shared::Node;
use ::tool_support::completeness::{nodes_completeness, used_records};
use ::tool_support::handlers::xiu::{file_stale, files_json, SymbolId};
use ::tool_support::handlers::{tool_failure, OneStateAnswer};
use ::tool_support::project::IndexedProject;
use serde_json::{json, Value};
use std::collections::HashSet;

/// `{"id", "places", "files"}` for `target`: its places (`find_references`) save those in a file still stale on disk
/// against the index (`file_stale`), whose lines may no longer be right (rule 57); `files` (`files_json`) names the
/// target's file and every place's file, a stale file's included. Its completeness is `nodes_completeness` of the
/// target with the kept name-only places counted; `used` holds those files' records, so a stale one gets the `stale`
/// reason and `staleFiles`. A failed store read is the `tool_failure` answer.
pub(super) fn read_references(project: &IndexedProject, target: &Node) -> OneStateAnswer {
    let search = |pattern: &str, max_hits: usize| search_project(project, pattern, max_hits);
    let io = ProjectIo { root: project.root(), search: &search };
    let places = match find_references(&orphans_store_over(project.graph().store()), &io, &target.id) {
        Ok(places) => places,
        Err(error) => return OneStateAnswer::Failed(tool_failure(&error.to_string())),
    };
    let mut paths: Vec<&str> = vec![target.file_path.as_str()];
    paths.extend(places.iter().map(|place| place.file.as_str()));
    let stale: HashSet<&str> = paths
        .iter()
        .copied()
        .filter(|file| path_within_root(project.root(), file).is_some_and(|path| file_stale(project, file, &path)))
        .collect();
    let kept: Vec<&Place> = places.iter().filter(|place| !stale.contains(place.file.as_str())).collect();
    let id = SymbolId { file: target.file_path.clone(), qualified_name: target.qualified_name.clone() };
    let body = json!({
        "id": id.to_string(),
        "places": kept.iter().copied().map(place_json).collect::<Vec<Value>>(),
        "files": files_json(project, &paths),
    });
    let name_only = kept.iter().filter(|place| place.name_only).count();
    OneStateAnswer::Answer {
        body: serde_json::to_string_pretty(&body).unwrap_or_default(),
        tail: String::new(),
        completeness: Some(nodes_completeness(project, [target], name_only, None)),
        used: used_records(project, paths),
    }
}

/// One place as rule 59 writes it.
fn place_json(place: &Place) -> Value {
    json!({
        "file": place.file,
        "line": place.line,
        "col": place.col,
        "end_col": place.end_col,
        "kind": place.kind,
        "verified": place.verified,
    })
}
