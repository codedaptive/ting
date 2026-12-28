use super::limit_hint;
use super::NeighbourSide;

pub(crate) fn neighbour_cut_line(side: NeighbourSide, limit: f64, total: usize) -> String {
    let shown = limit.floor() as usize;
    let word = match side {
        NeighbourSide::Callers => "callers",
        NeighbourSide::Callees => "callees",
    };
    format!("\n\n> Showing {shown} of {total} {word}; {}", limit_hint(total))
}
