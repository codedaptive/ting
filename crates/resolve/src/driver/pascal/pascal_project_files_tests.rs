// codechi:test rit
use super::pascal_fixture::project;
use super::{pascal_project_files, PascalMemo};

#[test]
fn zut_pascal_project_files() {
    let ctx = project(&[("src/A.pas", ""), ("lib/a.pas", ""), ("src/b.inc", ""), ("top.dfm", "")], vec![]);
    let memo = PascalMemo::default();
    let by_name = pascal_project_files(&ctx, &memo);
    let rows: [(&str, Option<Vec<&str>>); 4] = [
        ("a.pas", Some(vec!["lib/a.pas", "src/A.pas"])),
        ("b.inc", Some(vec!["src/b.inc"])),
        ("top.dfm", Some(vec!["top.dfm"])),
        ("A.pas", None),
    ];
    for (name, expected) in rows {
        let found: Option<Vec<&str>> = by_name.get(name).map(|files| files.iter().map(String::as_str).collect());
        assert_eq!(found, expected, "{name}");
    }
}
