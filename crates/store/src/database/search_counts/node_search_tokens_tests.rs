// codechi:test zit
use crate::database::test_store::node;
use crate::node_search_tokens;

#[test]
fn bm25_tokens_are_unicode61_columns_in_order() {
    let mut item = node("SRC/A_B", "Café.Run", "ignored.ts", 1);
    item.qualified_name = "Pkg::Call(x,y)".into();
    item.docstring = Some("ALPHA alpha".into());
    item.signature = Some("fn(x/y)".into());
    // Each column is tokenized separately; accents fold and punctuation splits.
    assert_eq!(node_search_tokens(&item), ["src", "a", "b", "cafe", "run", "pkg", "call", "x", "y", "alpha", "alpha", "fn", "x", "y"]);
}

#[test]
fn bm25_none_columns_add_no_tokens() {
    let mut item = node("i", "N", "ignored", 1);
    item.qualified_name = "Q".into();
    assert_eq!(node_search_tokens(&item), ["i", "n", "q"]);
}
