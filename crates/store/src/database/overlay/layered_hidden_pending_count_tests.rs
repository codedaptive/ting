// codechi:test zit
mod integration {
    use super::super::overlay_fixture_tests::fixture;

    #[test]
    fn zit_hidden_pending_count() {
        let f = fixture("hidden-pending_count");
        let shadow = f.layer.shadowed_reads().unwrap();
        for (base_pending, expected) in [(f.layer.base.counts().unwrap().pending_references, 2), (0, 0)] {
            assert_eq!(f.layer.hidden_pending_count(&shadow, base_pending).unwrap(), expected);
        }
    }
}
