// codechi:test zit
use super::named_child_of_kind;
use super::test_support::*;

#[test]
fn the_first_named_child_of_the_kind_is_found() {
    let source = "blk {\n  a = 1\n}\n";
    let kinds = with_first(source, "block", |block| {
        (
            named_child_of_kind(block, "identifier").map(|n| n.start_byte()),
            named_child_of_kind(block, "body").map(|n| n.kind().to_string()),
        )
    });
    assert_eq!(kinds, (Some(0), Some("body".to_string())));
}

#[test]
fn an_empty_block_has_no_body_child() {
    assert!(with_first("data \"t\" \"n\" {}\n", "block", |block| named_child_of_kind(block, "body").is_none()));
}

#[test]
fn a_grandchild_is_not_a_child() {
    assert!(with_first("x = var.a\n", "attribute", |attr| named_child_of_kind(attr, "variable_expr").is_none()));
}
