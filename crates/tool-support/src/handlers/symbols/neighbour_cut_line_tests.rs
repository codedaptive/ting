// codechi:test zut
use super::neighbour_cut_line;
use super::NeighbourSide::{Callees, Callers};

#[test]
fn neighbour_cut_line_by_side_and_total() {
    for (case, side, limit, total, expected) in [
        ("callers below cap", Callers, 1.0, 2,
            "\n\n> Showing 1 of 2 callers; pass limit: 2 to show all."),
        ("callers at cap", Callers, 20.0, 100,
            "\n\n> Showing 20 of 100 callers; pass limit: 100 to show all."),
        ("callers above cap", Callers, 20.0, 101,
            "\n\n> Showing 20 of 101 callers; pass limit: 100 for the most (the CLI --limit 101 shows all)."),
        ("callees below cap", Callees, 1.0, 2,
            "\n\n> Showing 1 of 2 callees; pass limit: 2 to show all."),
        ("callees above cap", Callees, 20.0, 101,
            "\n\n> Showing 20 of 101 callees; pass limit: 100 for the most (the CLI --limit 101 shows all)."),
        ("fractional callers", Callers, 1.5, 2,
            "\n\n> Showing 1 of 2 callers; pass limit: 2 to show all."),
        ("fractional callees", Callees, 1.5, 2,
            "\n\n> Showing 1 of 2 callees; pass limit: 2 to show all."),
    ] {
        assert_eq!(neighbour_cut_line(side, limit, total), expected, "{case}");
    }
}
