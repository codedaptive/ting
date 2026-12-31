// codechi:test zut
use super::razor_directive_refs;

fn refs(src: &[u8]) -> Vec<(String, u32, u32)> {
    razor_directive_refs(src, "component:c", "Login.cshtml").into_iter().map(|r| (r.reference_name, r.line, r.column)).collect()
}

#[test]
fn model_inherits_and_inject_name_their_types() {
    let src = b"@model App.ViewModels.LoginViewModel\n  @inherits LayoutBase<Shell>\n@inject ICatalogService<Item> catalog\n@inject string\n";
    let want = [("LoginViewModel", 1, 0), ("LayoutBase", 2, 0), ("Shell", 2, 0), ("ICatalogService", 3, 0), ("Item", 3, 0)];
    assert_eq!(refs(src), want.map(|(n, l, c)| (n.to_string(), l, c)));
}

#[test]
fn typeof_anywhere_on_a_line_when_capitalized() {
    let src = b"<a>@typeof( Shared.MainLayout ) @typeof(lower)</a> @typeof(Other)";
    assert_eq!(refs(src), [("MainLayout".to_string(), 1, 3), ("Other".to_string(), 1, 51)]);
}

#[test]
fn a_directive_not_at_the_line_start_is_not_one() {
    assert!(refs(b"<p>@model Foo</p>").is_empty());
}
