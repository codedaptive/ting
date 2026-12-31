// codechi:test zut
use crate::done::lineage::lineage_report_layouts;
use crate::lineage_storage_fixtures::run;

#[test]
fn zut_lineage_report_layouts() {
    for (layouts, expected) in [
        (vec![], vec![]),
        (vec!["plain"], vec!["plain"]),
        (vec!["sparse"], vec!["sparse"]),
        (vec!["sparse", "plain", "plain"], vec!["plain", "sparse"]),
        (vec!["given", "sparse", "plain"], vec!["plain", "sparse", "given"]),
    ] {
        let runs: Vec<_> = layouts.iter().map(|&layout| run(layout, &[("layout", layout)])).collect();
        assert_eq!(lineage_report_layouts(&runs), expected, "{layouts:?}");
    }
}
