// codechi:test zit
mod integration {
    use std::collections::HashMap;

    use super::super::layered_row_ids_fixture_tests::{fixture, DEPTH_ONE};
    use super::super::overlay_reference_ids::overlay_reference_ids;

    #[test]
    fn zit_maps_each_layered_id_to_the_overlay_row_a_write_acts_on() {
        let (_dir, layer) = fixture("overlay-reference-ids");
        let shadow = layer.write_shadow().unwrap();
        // 1: in place (overlay row 2); 2: visible base `util.put`, copied as overlay row 3, and repeated at the end;
        // 3: hidden base row; DEPTH_ONE + 1: overlay row 1; DEPTH_ONE + 2: the in-place row under its own id; 9: an
        // unknown base id; DEPTH_ONE + 9: an id of this layer, mapped though no row has it; 2 * DEPTH_ONE + 1: a deeper
        // layer's id.
        let ids = [1, 2, 3, DEPTH_ONE + 1, DEPTH_ONE + 2, 9, DEPTH_ONE + 9, 2 * DEPTH_ONE + 1, 2];
        let locals = layer.overlay.write_transaction(|rows| overlay_reference_ids(&layer, rows, &shadow, &ids)).unwrap();
        assert_eq!(locals, HashMap::from([(1, 2), (2, 3), (DEPTH_ONE + 1, 1), (DEPTH_ONE + 9, 9)]));
        assert_eq!(layer.overlay.counts().unwrap().pending_references, 2);
        assert_eq!(layer.shadowed_reads().unwrap().in_place, HashMap::from([(2, 1), (3, 2)]));
    }
}
