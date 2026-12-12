use super::NeighbourSide;

pub(crate) fn neighbour_cut_line(side: NeighbourSide, limit: f64, total: usize) -> String {
    match side {
        NeighbourSide::Callers if total <= 100 => format!(
            "\n\n> Showing {limit} of {total} callers; pass limit: {total} to show all."
        ),
        NeighbourSide::Callers => format!(
            "\n\n> Showing {limit} of {total} callers; pass limit: 100 for the most (the CLI --limit {total} shows all)."
        ),
        NeighbourSide::Callees => format!(
            "\n\n> Showing {limit} of {total} callees; pass `limit` (up to 100) to widen."
        ),
    }
}
