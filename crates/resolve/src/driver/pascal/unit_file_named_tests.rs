// codechi:test rit
use super::pascal_fixture::{pnode, project};
use super::{unit_file_named, PascalMemo};
use ::shared::NodeKind;

#[test]
fn zut_unit_file_named() {
    let ctx = project(
        &[
            ("src/JOSE.Core.pas", ""),
            ("a/utils.pas", ""),
            ("b/utils.pas", ""),
            ("lib/Helpers.pas", ""),
            ("lib/Headed.pas", ""),
        ],
        vec![
            pnode("jose", NodeKind::Module, "JOSE.Core", "JOSE.Core", "src/JOSE.Core.pas", 1),
            pnode("utils_a", NodeKind::Module, "Utils", "Utils", "a/utils.pas", 1),
            pnode("utils_b", NodeKind::Module, "Utils", "Utils", "b/utils.pas", 1),
            pnode("other", NodeKind::Module, "Other", "Other", "lib/Headed.pas", 1),
        ],
    );
    let memo = PascalMemo::default();
    let rows = [
        ("jose.core", "x.pas", Some("src/JOSE.Core.pas")),
        ("utils", "b/main.pas", Some("b/utils.pas")),
        ("utils", "a/main.pas", Some("a/utils.pas")),
        ("helpers", "x.pas", Some("lib/Helpers.pas")),
        ("headed", "x.pas", None),
        ("other", "x.pas", Some("lib/Headed.pas")),
        ("missing", "x.pas", None),
    ];
    for (lower, from, expected) in rows {
        assert_eq!(unit_file_named(lower, from, &ctx, &memo).as_deref(), expected, "{lower} from {from}");
    }
}
