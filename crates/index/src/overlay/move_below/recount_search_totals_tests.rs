use super::{catch_up_over_move_tests::node, recount_search_totals::recount_search_totals};
use shared::Node;
use store::{LayerSearchTotals, SearchTotals};

#[test]
fn recount_includes_hidden_tombstones_and_repeated_terms() {
    for (paths, own, hidden) in [
        (vec![], (0, 0), (0, 0)),
        (vec!["gone".to_string()], (0, 0), (1, 3)),
        (vec!["gone".into(), "held".into()], (1, 5), (2, 6)),
    ] {
        let actual = recount_search_totals(
            paths.iter(),
            &|path| match path {
                "gone" => vec![],
                _ => vec![Node { docstring: Some("run run".into()), ..node("own", 1) }],
            },
            &|path| vec![node(path, 1)],
        );
        assert_eq!(actual, LayerSearchTotals {
            own: SearchTotals { documents: own.0, tokens: own.1 },
            hidden: SearchTotals { documents: hidden.0, tokens: hidden.1 },
        }, "{paths:?}");
    }
}
