const FILE_BYTES: u64 = 40_000;
const NODE_BYTES: u64 = 20_000;
const EDGE_BYTES: u64 = 1_000;
const REFERENCE_BYTES: u64 = 3_000;
pub fn estimate_cold_resolve_peak_bytes(
    files: usize,
    nodes: usize,
    extracted_edges: usize,
    references: usize,
) -> u64 {
    [
        (files, FILE_BYTES),
        (nodes, NODE_BYTES),
        (extracted_edges, EDGE_BYTES),
        (references, REFERENCE_BYTES),
    ]
    .into_iter()
    .fold(0, |sum, (count, weight)| {
        sum.saturating_add(
            u64::try_from(count)
                .unwrap_or(u64::MAX)
                .saturating_mul(weight),
        )
    })
}
