// codechi:test zut
use super::silent_regions;

#[test]
fn a_comment_or_raw_region_runs_to_the_end_of_its_closing_tag() {
    let text = "a{% comment %}x{% endcomment %}b{%- raw -%}y{%- endraw -%}c";
    assert_eq!(silent_regions(text.as_bytes()), [(1, 31), (32, 58)]);
}

#[test]
fn an_unclosed_region_runs_to_the_end() {
    assert_eq!(silent_regions(b"x{% raw %}{% render 'a' %}"), [(1, 26)]);
}

#[test]
fn only_the_region_s_own_closing_tag_ends_it() {
    let text = "{% raw %}{% comment %}{% endcomment %}{% endraw %}";
    assert_eq!(silent_regions(text.as_bytes()), [(0, text.len())]);
}

#[test]
fn other_tags_open_nothing() {
    assert!(silent_regions(b"{% capture c %}{% endcapture %}{% # comment %}").is_empty());
}
