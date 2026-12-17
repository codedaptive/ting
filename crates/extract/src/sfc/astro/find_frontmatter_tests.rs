// codechi:test zut
use super::find_frontmatter;

#[test]
fn reads_the_lines_between_the_fences() {
    let src = b"\n  ---  \nconst a = 1;\nconst b = 2;\n---\n<p/>\n";
    let fm = find_frontmatter(src).unwrap_or_else(|| panic!("frontmatter"));
    assert_eq!(&src[fm.content.clone()], b"const a = 1;\nconst b = 2;");
    assert_eq!((fm.start_line, fm.end_line), (2, 4));
}

#[test]
fn adjacent_fences_give_empty_content() {
    let fm = find_frontmatter(b"---\n---\n<p/>").unwrap_or_else(|| panic!("frontmatter"));
    assert_eq!((fm.content.len(), fm.start_line, fm.end_line), (0, 1, 1));
}

#[test]
fn no_opening_fence_or_an_unclosed_one_is_none() {
    assert_eq!(find_frontmatter(b"<p/>\n---\n---\n"), None);
    assert_eq!(find_frontmatter(b"---\nconst broken = true;\n<div/>\n"), None);
    assert_eq!(find_frontmatter(b""), None);
    assert_eq!(find_frontmatter(b"\r\n---\r\na\r\n---\r\n").map(|f| f.start_line), Some(2), "a CR trims away");
}
