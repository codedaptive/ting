// codechi:test rit
use super::swift_memo::SwiftMemo;
use super::swift_types::SwiftTypes;
use crate::test_support::node_at;
use crate::test_support::swift_project;

const A: &str = "A.swift";
const B: &str = "B.swift";

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_path_fits_whole_as_a_tail_or_behind_a_module() {
    let ctx = swift_project(&[
        (A, "enum API {\n    struct Model {}\n}\n"),
        (B, "struct Date {}\n"),
    ]);
    let memo = SwiftMemo::default();
    let t = SwiftTypes::new(&ctx, &memo);
    let model = node_at(&ctx, A, 2);
    let date = node_at(&ctx, B, 1);
    assert!(t.fits_path(&model, "API::Model"));
    assert!(t.fits_path(&model, "Model"));
    assert!(!t.fits_path(&model, "Web::Model"));
    assert!(t.fits_path(&date, "Foundation::Date"));
    assert!(!t.fits_path(&date, "API::Date"));
}
