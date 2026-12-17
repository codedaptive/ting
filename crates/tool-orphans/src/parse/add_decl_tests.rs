// codechi:test zit
use std::collections::HashMap;

use super::add_decl::add_decl;
use crate::parse::Decl;

fn decl(row: u32, col: u32, name: &str) -> Decl {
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
fn declarations_with_one_row_and_name_share_a_key_in_insertion_order() {
    let mut decls = HashMap::new();
    add_decl(&mut decls, decl(2, 10, "same"));
    add_decl(&mut decls, decl(2, 0, "same"));
    add_decl(&mut decls, decl(2, 5, "other"));
    add_decl(&mut decls, decl(3, 0, "same"));

    let cols: Vec<u32> = decls[&(2, "same".to_string())].iter().map(|d| d.col).collect();
    assert_eq!(cols, vec![10, 0]);
    assert_eq!(decls[&(2, "other".to_string())].len(), 1);
    assert_eq!(decls[&(3, "same".to_string())].len(), 1);
    assert_eq!(decls.len(), 3);
}
