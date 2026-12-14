//! Shared checks for hosts and test doubles. Fixtures provide the expected behavior of each service.

use crate::{CliCommand, CliCommandRequest, CliIndexGate, ProjectHandle, Projects, Tool, ToolListing};
use std::path::Path;

pub mod fresh_sync;
mod savings;
pub use savings::savings_session;

/// A handle identifies the root supplied to the opener, independent of its data folder.
pub fn project_handle(handle: &dyn ProjectHandle, root: &Path) {
    assert_eq!(handle.root(), root);
    assert_eq!(handle.graph().counts().unwrap().nodes, handle.reader().node_count());
    assert!(handle.sources().load_deprioritize_patterns(root).is_empty());
    assert!(handle.search().search_nodes("missing", &[], 1).unwrap().is_empty());
    assert!(handle.layer_ids().unwrap().is_empty());
}

/// The fixture opens two canonical paths and rejects a closed child or unavailable folder.
pub fn projects(table: &dyn Projects, root: &Path) {
    for path in [root, &root.join("child")] {
        project_handle(table.open(path).unwrap().as_ref(), path);
        for folder in [None, Some("other")] {
            project_handle(table.open_in(path, folder).unwrap().as_ref(), path);
        }
        assert!(table.open_in(path, Some("bad")).is_err());
    }
    assert!(table.open(&root.join("closed")).is_err());
}

/// Exact membership includes supplied names and excludes absent, empty and differently cased names.
pub fn tool_listing(listing: &dyn ToolListing, names: &[&str]) {
    for name in names
        .iter()
        .copied()
        .chain(["", "node", "Node", "grep", "explore", "absent"])
    {
        assert_eq!(listing.is_listed(name), names.contains(&name), "{name}");
    }
}

/// Check each start against the expected coverage for the selected tool, root and folder.
pub fn cli_index_gate(
    gate: &dyn CliIndexGate,
    projects: &dyn Projects,
    root: &Path,
    cases: &[(&str, &Path, Option<&str>, bool)],
) {
    assert!(!cases.is_empty());
    for &(tool, start, folder, expected) in cases {
        assert_eq!(
            gate.uncovered(tool, start, root, folder, projects),
            expected,
            "{tool} {start:?} {folder:?}"
        );
    }
}

/// Registration uses the tool's stable key. The registry may replace a stale name in its schema.
pub fn tool(tool: &dyn Tool) {
    let name = tool.name();
    assert!(!name.trim().is_empty());
    let definition = tool.definition();
    assert!(definition.is_object(), "{name}");
    assert!(definition["inputSchema"].is_object(), "{name}: {definition}");
    assert_eq!(tool.name(), name);
}

/// A server-selected command declines its own root. A picker may choose one or decline this request.
pub fn cli_command(command: &dyn CliCommand, request: &CliCommandRequest, picks: bool, root: Option<&Path>) {
    assert!(picks || root.is_none());
    assert_eq!(command.picks_its_own_index(), picks);
    assert_eq!(command.own_index_root(request).as_deref(), root);
}

/// Check a plain project with a parseWidget definition and its source file.
pub fn populated_project(handle: &dyn ProjectHandle, root: &Path) {
    use graph_api::GraphError;
    project_handle(handle, root);
    assert_eq!(handle.count_changes(), Some(1));
    assert!(matches!(handle.vcs().own_repository(root), Ok(ccvcslib::OwnRepository::None)));
    let node = handle.graph().node_by_id("parse").unwrap().unwrap();
    assert_eq!(node.name, "parseWidget");
    assert_eq!(handle.reader().nodes_by_name(&node.name), [node.clone()]);
    let source = handle.sources().read_bounded_source(&root.join(&node.file_path)).unwrap();
    assert_eq!(source.bytes.unwrap(), b"fn parseWidget() {}");
    assert_eq!(handle.search().search_nodes(&node.name, &[], 1).unwrap()[0].node.id, node.id);
    assert!(!handle.has_base());
    assert_eq!(handle.graph().completion().unwrap(), graph_api::IndexCompletion::Complete);
    assert!(handle.graph().db_size_bytes() > 0);
    assert_eq!(handle.graph().wal_size_bytes(), 0);
    assert!(!handle.graph().copied_in().unwrap());
    assert!(graph_api::stale_layer_states(handle.graph()).is_none());
    assert!(handle.graph().failed_references_with_full_name(&[]).unwrap().is_empty());
    assert!(matches!(handle.read_state(|p| Ok(p.reader().node_count())).unwrap(),
        graph_data::StateRead::Read { value: 1, states } if states.len() == 1 && states[0].writes == 1));
    handle.record_error(GraphError::ReadOnly);
    handle.record_error(GraphError::ReservedPin);
    assert!(matches!(handle.read_state(|_| Ok(())), Err(GraphError::ReadOnly)));
    assert!(handle.take_error().is_none());
    handle.answer(|p| p.record_error(GraphError::ReadOnly));
    assert!(handle.take_error().is_none());
}

/// With a new widget.rs above the base, the overlay id identifies its merged definition.
pub fn overlay_project(handle: &dyn ProjectHandle) {
    assert!(handle.has_base());
    let ids = handle.layer_ids().unwrap();
    assert_eq!(ids.as_slice(), ["parse"]);
    let node = handle.graph().node_by_id(&ids[0]).unwrap().unwrap();
    assert_eq!(node.name, "parseWidget");
    assert_eq!(handle.search().search_nodes(&node.name, &[], 1).unwrap()[0].node.id, node.id);
    assert_eq!(handle.layer_ids().unwrap(), ids);
}

/// An overlay can be identical to its base.
pub fn unchanged_overlay(handle: &dyn ProjectHandle) {
    assert!(handle.has_base());
    assert!(handle.layer_ids().unwrap().is_empty());
    assert_eq!(handle.graph().layer_stamps().unwrap().len(), 2);
    assert!(graph_api::stale_layer_states(handle.graph()).is_none());
}

/// An indexed directory and an unindexed sibling under a launch folder outside git.
pub fn selection(table: &dyn Projects, root: &Path, folder: Option<&str>) {
    let index = root.join("indexed");
    let child = index.join("child");
    let other = root.join("other");
    assert_eq!(table.data_folder().as_deref(), folder);
    for builder in [false, true] {
        assert_eq!(table.select_index(&child, builder).as_ref(), Some(&index));
        assert!(table.select_index(&other, builder).is_none());
    }
    let anchor = crate::RepoAnchor { launch_dir: index.clone(), root: index.clone(), common_dir: None };
    assert_eq!(table.admission(&anchor, &child), None);
    assert!(table.admission(&anchor, &other).is_some_and(|text| !text.is_empty()));
    assert!(table.mismatch(&child, &index).is_none());
}
