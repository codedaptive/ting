// codechi:test zut
use super::Frontmatter;

#[test]
fn compares_by_every_field() {
    let fm = Frontmatter { content: 4..20, start_line: 1, end_line: 3 };
    assert_eq!(fm.clone(), fm);
    assert_ne!(Frontmatter { end_line: 4, ..fm.clone() }, fm);
}
