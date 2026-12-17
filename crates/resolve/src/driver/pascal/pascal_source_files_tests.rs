// codechi:test rit
use super::pascal_fixture::project;
use super::{pascal_source_files, PascalMemo};

#[test]
fn zut_pascal_source_files() {
    let ctx = project(&[("a.pas", ""), ("b.dfm", ""), ("c.inc", ""), ("d.txt", ""), ("e.DPR", "")], vec![]);
    let memo = PascalMemo::default();
    assert_eq!(pascal_source_files(&ctx, &memo), ["a.pas", "c.inc", "e.DPR"]);
}
