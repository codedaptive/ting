use super::layer_resolve_batch::layer_resolve_batch;

#[test]
fn layer_resolve_batch_defaults_to_the_layer_batch_and_keeps_an_explicit_one() {
    for (asked, expected) in [(0, 500), (1, 1), (5_000, 5_000)] {
        assert_eq!(layer_resolve_batch(asked), expected, "asked {asked}");
    }
}
