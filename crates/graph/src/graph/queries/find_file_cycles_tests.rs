// codechi:test zut
//! Strongly connected file import groups.

use super::find_file_cycles;

fn pairs(edges: &[(&str, &str)]) -> Vec<(String, String)> {
    edges
        .iter()
        .map(|(a, b)| ((*a).into(), (*b).into()))
        .collect()
}

#[test]
fn zut_no_loop_including_diamond_and_empty_graph() {
    assert_eq!(
        find_file_cycles(&pairs(&[("a", "b"), ("a", "c"), ("b", "d"), ("c", "d")])),
        Vec::<Vec<String>>::new()
    );
    assert_eq!(find_file_cycles(&[]), Vec::<Vec<String>>::new());
    assert_eq!(
        find_file_cycles(&pairs(&[("a", "a")])),
        Vec::<Vec<String>>::new()
    );
}

#[test]
fn zut_overlapping_loops_form_one_knot() {
    assert_eq!(
        find_file_cycles(&pairs(&[("a", "b"), ("b", "a"), ("a", "c"), ("c", "b")])),
        vec![vec!["a", "b", "c"]]
    );
    assert_eq!(
        find_file_cycles(&pairs(&[("a", "b"), ("b", "a"), ("a", "c"), ("c", "a")])),
        vec![vec!["a", "b", "c"]]
    );
}

#[test]
fn zut_separate_knots_smallest_first_exclude_connectors() {
    assert_eq!(
        find_file_cycles(&pairs(&[
            ("p", "q"),
            ("q", "r"),
            ("r", "p"),
            ("q", "x"),
            ("x", "a"),
            ("a", "b"),
            ("b", "a")
        ])),
        vec![vec!["a", "b"], vec!["p", "q", "r"]]
    );
}

#[test]
fn zut_pair_order_does_not_change_report() {
    let mut edges = pairs(&[
        ("a", "b"),
        ("b", "c"),
        ("c", "a"),
        ("d", "e"),
        ("e", "d"),
        ("c", "d"),
    ]);
    assert_eq!(
        find_file_cycles(&edges),
        vec![vec!["d", "e"], vec!["a", "b", "c"]]
    );
    edges.reverse();
    assert_eq!(
        find_file_cycles(&edges),
        vec![vec!["d", "e"], vec!["a", "b", "c"]]
    );
}

#[test]
fn zut_deep_chain_with_back_edge_forms_one_group() {
    let mut edges: Vec<_> = (0..200_000)
        .map(|i| (format!("f{i}"), format!("f{}", i + 1)))
        .collect();
    edges.push(("f200000".into(), "f0".into()));
    let groups = find_file_cycles(&edges);
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].len(), 200_001);
}

#[test]
fn zut_files_within_group_are_byte_ordered() {
    assert_eq!(
        find_file_cycles(&pairs(&[("B", "a"), ("a", "B")])),
        vec![vec!["B", "a"]]
    );
}

#[test]
fn zut_equal_size_groups_use_locale_order() {
    assert_eq!(
        find_file_cycles(&pairs(&[("B", "Z"), ("Z", "B"), ("a", "b"), ("b", "a")])),
        vec![vec!["a", "b"], vec!["B", "Z"]]
    );
}
