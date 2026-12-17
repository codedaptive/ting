// codechi:test zut
use crate::orphans::last_segment;

#[test]
fn path_last_segment_drops_generic_arguments() {
    for (reference, expected) in [
        ("std::fmt::Display", "Display"),
        ("std::convert::From<T>", "From"),
        ("Framework.Model<T>", "Model"),
        ("pkg/path/Type", "Type"),
        ("  rust::fmt::Debug  ", "Debug"),
    ] {
        assert_eq!(last_segment(reference), expected, "{reference}");
    }
}
