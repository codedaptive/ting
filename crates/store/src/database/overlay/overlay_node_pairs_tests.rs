mod integration {
    use super::super::overlay_fixture_tests::fixture;
    use super::super::overlay_node_pairs::overlay_node_pairs;
    use crate::NodePair;

    #[test]
    fn reads_the_stored_layer_and_base_columns() {
        let f = fixture("overlay-pairs");
        let pair = NodePair { base_node_id: "old-a".into(), layer_node_id: "new-a".into() };
        f.layer.replace_node_pairs("a.ts", std::slice::from_ref(&pair)).unwrap();
        assert_eq!(overlay_node_pairs(&f.layer.overlay).unwrap(), [pair]);
    }
}
