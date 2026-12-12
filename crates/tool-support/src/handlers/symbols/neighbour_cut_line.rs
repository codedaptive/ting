use super::{limit_hint, NeighbourSide};

pub(crate) fn neighbour_cut_line(side: NeighbourSide, limit: f64, total: usize) -> String {
    let word = match side {
        NeighbourSide::Callers => "callers",
        NeighbourSide::Callees => "callees",
    };
    format!("\n\n> Showing {limit} of {total} {word}; {}", limit_hint(total))
}
