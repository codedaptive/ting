use tool_protocol::ProjectHandle;
use super::*;

/// The symbol's lookup and, when it names types, their subtypes within `depth` and the records of
/// the files the answer shows (each type's, then its subtypes'), read on `project`; when nothing is
/// named the symbol, the search's names for it.
pub(super) fn read_implementations(
    project: &dyn ProjectHandle,
    root: &Path,
    symbol: &str,
    file: Option<&str>,
    depth: u32,
) -> Result<Found, GraphError> {
    let packages = GoPackageReader::new(root);
    let package_of = |path: &str| packages.package_of(path);
    let found = lookup_symbol_nodes(&graph_lookup::ProjectLookup(project), symbol, Some(&package_of)).nodes;
    let Some(first) = found.first() else {
        return Ok(Found::Nothing(suggested_names(project, symbol)));
    };
    let targets: Vec<Node> =
        found.iter().filter(|node| can_have_hierarchy(node)).cloned().collect();
    if targets.is_empty() {
        return Ok(Found::NotAType(first.clone()));
    }
    let grouped = group_definitions(&targets, file);
    let collected = collect_implementations(
        grouped.groups,
        depth,
        &mut |focus| build_type_hierarchy(project.reader(), focus, false),
        &mut |path| String::from_utf8(project.sources().read_unbounded_source(&root.join(path)).ok()?).ok(),
    );
    let shown = collected
        .iter()
        .flat_map(|entry| entry.group.iter().chain(entry.rows.iter().map(|row| &row.node)));
    let used = used_records(project, shown.map(|node| node.file_path.as_str()));
    Ok(Found::Types { filtered_out: grouped.filtered_out, collected, used })
}
