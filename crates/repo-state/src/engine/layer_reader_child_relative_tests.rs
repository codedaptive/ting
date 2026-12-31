// codechi:test zut
use super::layer_reader::LayerReader;

#[test]
fn child_relative_joins_the_parent_and_child() {
    for (rel, name, expected) in [("", "a", "a"), ("src", "a", "src/a")] {
        assert_eq!(LayerReader::child_relative(rel, name), expected, "{rel:?}, {name:?}");
    }
}
