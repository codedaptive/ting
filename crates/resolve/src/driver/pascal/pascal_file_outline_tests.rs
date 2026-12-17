// codechi:test rit
use super::pascal_fixture::{ids, pnode, project};
use super::{pascal_file_outline, PascalMemo};
use ::shared::{Node, NodeKind};

fn at(column: u32, line: u32, n: Node) -> Node {
    Node { start_column: column, start_line: line, ..n }
}

#[test]
fn zut_pascal_file_outline() {
    let ctx = project(
        &[("a.pas", ""), ("b.pas", "")],
        vec![
            pnode("unit_a", NodeKind::Module, "A", "A", "a.pas", 1),
            pnode("foo", NodeKind::Class, "TFoo", "TFoo", "a.pas", 3),
            pnode("rec", NodeKind::Struct, "TRec", "TRec", "a.pas", 5),
            at(10, 2, pnode("sysutils", NodeKind::Import, "SysUtils", "SysUtils", "a.pas", 2)),
            at(5, 2, pnode("classes", NodeKind::Import, "Classes", "Classes", "a.pas", 2)),
            at(0, 1, pnode("math", NodeKind::Import, "Math", "Math", "a.pas", 1)),
            at(0, 9, pnode("a_top", NodeKind::Function, "Top", "Top", "a.pas", 9)),
            at(2, 1, pnode("top", NodeKind::Function, "Top", "Top", "b.pas", 1)),
            at(4, 2, pnode("lost", NodeKind::Function, "Lost", "Lost", "b.pas", 2)),
            at(0, 3, pnode("run", NodeKind::Method, "Run", "TFoo::Run", "b.pas", 3)),
            at(0, 4, pnode("inner", NodeKind::Function, "Inner", "Outer::Inner", "b.pas", 4)),
        ],
    );
    let memo = PascalMemo::default();
    let rows: [(&str, Vec<&str>, Vec<&str>, u32, bool); 2] = [
        ("a.pas", vec!["foo", "rec"], vec!["math", "classes", "sysutils"], u32::MAX, true),
        ("b.pas", vec![], vec![], 2, false),
    ];
    for (path, classes, imports, routine_column, headed) in rows {
        let outline = pascal_file_outline(path, &ctx, &memo);
        assert_eq!(ids(&outline.classes), classes, "{path} classes");
        assert_eq!(ids(&outline.imports), imports, "{path} imports");
        assert_eq!(outline.routine_column, routine_column, "{path} routine column");
        assert_eq!(outline.headed, headed, "{path} headed");
    }
}
