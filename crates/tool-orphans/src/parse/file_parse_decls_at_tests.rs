// codechi:test zit
use crate::parse::{Decl, FileParse};

fn declaration(row: u32, col: u32, name: &str) -> Decl {
    Decl {
        row,
        col,
        name: name.into(),
        test: true,
        main: false,
        type_path: None,
        extension: false,
        requirements: None,
    }
}

#[test]
fn no_column_returns_all_declarations_at_the_row_and_name() {
    let mut parsed = FileParse::default();
    parsed.decls.insert(
        (3, "same".into()),
        vec![declaration(3, 2, "same"), declaration(3, 20, "same")],
    );
    parsed.decls.insert((4, "same".into()), vec![declaration(4, 2, "same")]);
    parsed.decls.insert((3, "other".into()), vec![declaration(3, 2, "other")]);

    let columns: Vec<_> = parsed.decls_at(3, None, "same").iter().map(|d| d.col).collect();
    assert_eq!(columns, vec![2, 20]);
    assert!(parsed.decls_at(5, None, "same").is_empty());
}

#[test]
fn known_column_selects_only_the_matching_declaration() {
    let mut parsed = FileParse::default();
    parsed.decls.insert(
        (3, "same".into()),
        vec![declaration(3, 2, "same"), declaration(3, 20, "same")],
    );

    let columns: Vec<_> = parsed.decls_at(3, Some(20), "same").iter().map(|d| d.col).collect();
    assert_eq!(columns, vec![20]);
    assert!(parsed.decls_at(3, Some(9), "same").is_empty());
}
