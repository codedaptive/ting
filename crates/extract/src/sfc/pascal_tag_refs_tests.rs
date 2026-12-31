// codechi:test zut
use super::pascal_tag_refs;
use ::shared::Language;

fn refs(src: &[u8], covered: &[(u32, u32)], skip: &[&str]) -> Vec<(String, u32, u32)> {
    pascal_tag_refs(src, covered, skip, "component:c", "a.astro", Language::Astro)
        .into_iter()
        .map(|r| (r.reference_name, r.line, r.column))
        .collect()
}

#[test]
fn finds_pascal_case_tags_outside_covered_lines() {
    let src = b"<Layout title=\"x\">\n  <PostCard /><div/>\n</Layout>\n<Fragment/>\n<Hidden/>";
    let got = refs(src, &[(4, 4)], &["Fragment"]);
    assert_eq!(got, [("Layout".into(), 1, 1), ("PostCard".into(), 2, 3)]);
}

#[test]
fn a_name_ends_at_a_word_boundary() {
    // `\b` after a trailing `$` and a non-word character fails, so the match backs off to before the `$`.
    assert_eq!(refs(b"<A$b x><B$>", &[], &[]), [("A$b".into(), 1, 1), ("B".into(), 1, 8)]);
}
