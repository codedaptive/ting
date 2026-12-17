// codechi:test zut
use super::astro_template_calls;

fn calls(src: &[u8], covered: &[(u32, u32)]) -> Vec<(String, u32, u32)> {
    astro_template_calls(src, covered, "component:c", "a.astro").into_iter().map(|r| (r.reference_name, r.line, r.column)).collect()
}

#[test]
fn finds_calls_in_complete_groups_and_in_one_left_open() {
    // The fork's "should extract calls from a multiline expression opening line".
    let src = b"<ul>\n  {posts.map((post) => (\n    <li>{render(post)}</li>\n  ))}\n</ul>\n";
    assert_eq!(calls(src, &[]), [("posts.map".into(), 2, 2), ("render".into(), 3, 8)]);
}

#[test]
fn the_open_group_is_placed_at_the_line_s_last_brace() {
    let src = b"<time>{fmt(d)}</time>{list.map((x) => {";
    assert_eq!(calls(src, &[]), [("fmt".into(), 1, 6), ("list.map".into(), 1, 38)]);
}

#[test]
fn skips_covered_lines_comments_and_keywords() {
    let src = b"{a(1)}\n{/* b(1) */}\n{await c(1)} {function(){}}";
    assert_eq!(calls(src, &[(0, 0)]), [("c".into(), 3, 6)]);
}
