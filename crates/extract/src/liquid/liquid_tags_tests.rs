// codechi:test zut
use super::LIQUID_TAGS;

fn tags(text: &str) -> Vec<(String, String, String)> {
    let re = LIQUID_TAGS.as_ref().expect("compiles");
    re.captures_iter(text.as_bytes())
        .map(|c| {
            let s = |i: usize| c.get(i).map_or(String::new(), |m| String::from_utf8_lossy(m.as_bytes()).into_owned());
            (s(0), s(1), s(2))
        })
        .collect()
}

#[test]
fn a_tag_runs_to_the_first_close_with_its_name_and_body() {
    assert_eq!(tags("{% render 'card' %}"), [("{% render 'card' %}".into(), "render".into(), " 'card' ".into())]);
    assert_eq!(tags("{%- liquid\n  x\n-%}")[0].1, "liquid");
    assert_eq!(tags("{%- liquid\n  x\n-%}")[0].2, "\n  x\n");
}

#[test]
fn an_inline_comment_is_named_hash_and_swallows_a_tag_inside_it() {
    assert_eq!(tags("{% # {% render 'ghost' %}"), [("{% # {% render 'ghost' %}".into(), "#".into(), " {% render 'ghost' ".into())]);
}

#[test]
fn the_body_may_span_lines_and_tags_do_not_overlap() {
    let got = tags("a {% assign x = 1\n %} b {%comment%}");
    assert_eq!(got.iter().map(|t| t.1.as_str()).collect::<Vec<_>>(), ["assign", "comment"]);
}
