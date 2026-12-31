use super::FileBundle;

pub(crate) fn cold_peak_bytes(bundles: &[FileBundle]) -> u64 {
    let (mut files, mut nodes, mut edges, mut references) = (0, 0, 0, 0);
    for bundle in bundles {
        files += usize::from(bundle.record.is_some());
        nodes += bundle.nodes.len();
        edges += bundle.edges.len();
        references += bundle.references.len();
    }
    ::resolve::store_driver::estimate_cold_resolve_peak_bytes(files, nodes, edges, references)
}
