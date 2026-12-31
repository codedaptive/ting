// codechi:test rit
use super::pascal_fixture::{pnode, project};
use super::{used_unit_files, PascalMemo};
use ::shared::NodeKind;

#[test]
fn zut_used_unit_files() {
    let ctx = project(
        &[
            ("src/main.pas", "unit Main;\n{$I impl.inc}\n"),
            ("src/impl.inc", ""),
            ("src/utils.pas", ""),
            ("src/core.pas", ""),
            ("src/extra.pas", ""),
            ("src/lone.pas", ""),
        ],
        vec![
            pnode("main", NodeKind::Module, "Main", "Main", "src/main.pas", 1),
            pnode("use_utils", NodeKind::Import, "Utils", "Utils", "src/main.pas", 3),
            pnode("use_core", NodeKind::Import, "Core", "Core", "src/main.pas", 2),
            pnode("use_self", NodeKind::Import, "Main", "Main", "src/main.pas", 4),
            pnode("use_nope", NodeKind::Import, "Nope", "Nope", "src/main.pas", 5),
            pnode("use_core_again", NodeKind::Import, "Core", "Core", "src/impl.inc", 1),
            pnode("use_extra", NodeKind::Import, "Extra", "Extra", "src/impl.inc", 2),
            pnode("utils", NodeKind::Module, "Utils", "Utils", "src/utils.pas", 1),
            pnode("core", NodeKind::Module, "Core", "Core", "src/core.pas", 1),
            pnode("extra", NodeKind::Module, "Extra", "Extra", "src/extra.pas", 1),
        ],
    );
    let memo = PascalMemo::default();
    let rows: [(&str, Vec<&str>); 3] = [
        ("src/main.pas", vec!["src/core.pas", "src/utils.pas", "src/extra.pas"]),
        ("src/impl.inc", vec!["src/core.pas", "src/utils.pas", "src/extra.pas"]),
        ("src/lone.pas", vec![]),
    ];
    for (from, expected) in rows {
        assert_eq!(&*used_unit_files(from, &ctx, &memo), expected, "{from}");
    }
}
