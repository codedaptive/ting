// codechi:test zut
use crate::done::lineage::expected_difference;

#[test]
fn zut_expected_difference() {
    let table = "# header\n\nnine-levels\t1.1.8\tfirst\nnine-levels\t1.1.8\tsecond\n";
    for (check, version, reason) in [
        ("nine-levels", "1.1.8 (972246e06ceb)", Some("first")),
        ("nine-levels", "1.1.8", Some("first")),
        ("nine-levels", "1.1.80", None),
        ("nine-levels", "1.2.0", None),
        ("eight-levels", "1.1.8", None),
    ] {
        assert_eq!(expected_difference(table, check, version).as_deref(), reason, "{check} {version}");
    }
    assert_eq!(
        expected_difference(include_str!("../../../done/lineage/expected-differences.tsv"), "nine-levels", "1.1.8"),
        Some("1.1.8 predates rule 81: a ninth level is answered from its stack (layer_bases MAX_BASES 8, open_layer_base MAX_LAYER_DEPTH 8)".into())
    );
}
