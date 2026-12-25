// codechi:test zut
use std::cell::RefCell;

use super::answer_key_page::answer_key_page;
use super::rank_fixture::{catalog, node};

#[test]
fn answer_key_page_orders_groups_and_fetches_only_the_window() {
    let nodes: Vec<_> = ["h", "g", "f", "e", "d", "c", "b", "a"]
        .iter()
        .enumerate()
        .map(|(i, id)| ::shared::Node { start_line: i as u32 + 1, ..node(id, "name", "same.rs") })
        .collect();
    for reversed in [false, true] {
        let mut rows = nodes.clone();
        if reversed { rows.reverse(); }
        let catalog = catalog(&rows);
        for (offset, take, missing, expected, forbidden) in [
            (1, 1, "", vec!["b"], vec!["d", "e", "f", "g", "h"]),
            (2, 2, "", vec!["a", "f"], vec!["g", "h"]),
            (4, 3, "", vec!["e", "d", "h"], vec!["a", "b", "c"]),
            (3, 2, "", vec!["f", "e"], vec!["a", "b", "c", "g", "h"]),
            (8, 2, "", vec![], vec!["a", "b", "c", "d", "e", "f", "g", "h"]),
            (0, 3, "b", vec!["c", "a"], vec!["d", "e", "f", "g", "h"]),
        ] {
            let groups = [["a", "b", "c"].as_slice(), ["d", "e", "f"].as_slice(), ["g", "h"].as_slice()]
                .into_iter()
                .map(|group| group.iter().rev().map(|id| catalog.by_id[*id]).collect::<Vec<_>>())
                .collect::<Vec<_>>();
            let fetched = RefCell::new(Vec::<String>::new());
            let nodes_of = |ids: &[&str]| {
                fetched.borrow_mut().extend(ids.iter().map(|id| (*id).to_string()));
                Ok(nodes.iter().filter(|n| n.id != missing && ids.contains(&n.id.as_str())).cloned().collect())
            };
            let places = answer_key_page(&catalog, groups, offset, take, &nodes_of).unwrap();
            let got: Vec<_> = places.iter().map(|&at| catalog.rows[at].id.as_str()).collect();
            assert_eq!(got, expected, "reversed {reversed}, offset {offset}, take {take}, missing {missing}");
            assert!(forbidden.iter().all(|id| !fetched.borrow().iter().any(|f| f == id)), "reversed {reversed}, offset {offset}: {:?}", fetched.borrow());
        }
        let group = vec![catalog.by_id["a"], catalog.by_id["b"]];
        let error = answer_key_page(&catalog, [group], 0, 1, &|_| Err("fetch failed".into()));
        assert_eq!(error.unwrap_err(), "fetch failed");
    }
}
