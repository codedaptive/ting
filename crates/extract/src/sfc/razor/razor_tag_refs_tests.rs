// codechi:test zut
use super::razor_tag_refs;

fn refs(src: &[u8]) -> Vec<(String, u32, u32)> {
    razor_tag_refs(src, "component:c", "Index.razor").into_iter().map(|r| (r.reference_name, r.line, r.column)).collect()
}

#[test]
fn component_tags_and_their_type_arguments() {
    let src = b"<div>\n  <ToastComponent />\n  <Grid TItem=\"Models.CatalogItem\" TKey=\"int\"></Grid>\n</div>\n";
    let want = [("ToastComponent", 2, 3), ("Grid", 3, 3), ("CatalogItem", 3, 0)];
    assert_eq!(refs(src), want.map(|(n, l, c)| (n.to_string(), l, c)));
}

#[test]
fn skips_html_closing_tags_and_blazor_s_own_components() {
    assert!(refs(b"<div><input /></div>\n<EditForm Model=\"m\"><InputText /></EditForm>\n<Router>").is_empty());
}
