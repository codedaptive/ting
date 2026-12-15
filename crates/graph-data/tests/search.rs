use graph_data::dominant_file;

#[test]
fn winner_and_runner_up() {
    assert_eq!(dominant_file([]), None);
    assert_eq!(dominant_file([("a", 19)]), None);
    let only = dominant_file([("a", 20)]).unwrap();
    assert_eq!((only.file_path.as_str(), only.edge_count, only.next_edge_count), ("a", 20, 0));
    assert_eq!(dominant_file([("a", 21), ("b", 3), ("c", 2)]).unwrap().next_edge_count, 3);
}
