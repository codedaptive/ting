// codechi:test zit
use super::{element_bindings, TagAttr};

fn attr(name: &str, value: Option<std::ops::Range<usize>>) -> TagAttr {
    TagAttr { name: name.into(), value }
}

#[test]
fn v_for_aliases_and_slot_props_are_bound_and_the_source_is_kept() {
    let s = b"(item, i) in items|{ row, toggle }";
    let (own, pre, source) = element_bindings(s, &[attr("v-for", Some(0..18)), attr("#default", Some(19..34))]);
    let mut names: Vec<String> = own.unwrap_or_default().into_iter().collect();
    names.sort();
    assert_eq!(names, ["i", "item", "row", "toggle"]);
    assert!(!pre);
    assert_eq!(source.map(|r| &s[r]), Some(&b"items"[..]));
}

#[test]
fn v_pre_and_plain_attributes() {
    let (own, pre, source) = element_bindings(b"x", &[attr("v-pre", None), attr("class", Some(0..1))]);
    assert_eq!((own, pre, source), (None, true, None));
    let (own, _, source) = element_bindings(b"items", &[attr("v-for", Some(0..5))]);
    assert_eq!((own, source), (None, None), "a v-for that does not split binds nothing");
}
