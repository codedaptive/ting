// codechi:test zit
use super::{find_tag_occurrences, silent_regions, TagOccurrence};

fn find(text: &str, tags: &str, args: &str) -> Vec<TagOccurrence> {
    let view = text.as_bytes();
    find_tag_occurrences(view, &silent_regions(view), tags, args)
}

#[test]
fn a_braced_tag_gives_its_start_match_length_groups_and_tag_end() {
    let got = find("ab{%- render 'card', x: 1 -%}", "render|include", r#"['"]([^'"]+)['"]"#);
    assert_eq!(got, [TagOccurrence { index: 2, len: 17, groups: vec![Some((6, 12)), Some((14, 18))], text_end: 29 }]);
}

#[test]
fn both_spellings_are_found_and_sorted_by_offset() {
    let text = "{% liquid\n  render 'b'\n%}{% render 'a' %}";
    let got: Vec<usize> = find(text, "render", r#"['"]([^'"]+)['"]"#).iter().map(|o| o.index).collect();
    assert_eq!(got, [12, 25]);
}

#[test]
fn a_tag_in_a_silent_region_is_skipped() {
    let text = "{% raw %}{% render 'a' %}{% endraw %}{% render 'b' %}";
    let got: Vec<usize> = find(text, "render", r#"['"]([^'"]+)['"]"#).iter().map(|o| o.index).collect();
    assert_eq!(got, [37]);
}

#[test]
fn a_tag_needs_whitespace_before_its_arguments() {
    assert!(find("{% render'a' %}{% rendering 'a' %}", "render", r#"['"]([^'"]+)['"]"#).is_empty());
}
