//! Shared checks for hosts and test doubles. Fixtures provide the expected behavior of each service.

use crate::{CliCommand, CliCommandRequest, CliIndexGate, ProjectHandle, Projects, Tool, ToolListing};
use std::path::Path;

pub mod fresh_sync;
mod savings;
pub use savings::{savings_session, Credit, Record, TestSavings};

/// A handle identifies the root supplied to the opener, independent of its data folder.
pub fn project_handle(handle: &dyn ProjectHandle, root: &Path) {
    assert_eq!(handle.root(), root);
}

/// The fixture opens two canonical paths, refuses a closed child and rejects the bad folder.
pub fn projects(table: &dyn Projects, root: &Path) {
    for path in [root, &root.join("child")] {
        project_handle(table.open(path).unwrap().as_ref(), path);
        for folder in [None, Some("other")] {
            project_handle(table.open_in(path, folder).unwrap().as_ref(), path);
        }
        assert_eq!(
            table.open_in(path, Some("bad")).err().as_deref(),
            Some("unavailable: bad")
        );
    }
    assert_eq!(table.open(&root.join("closed")).err().as_deref(), Some("closed"));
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
