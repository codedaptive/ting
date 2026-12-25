// codechi:test zut
use std::collections::BTreeMap;

use super::linked_file::linked_file;

#[test]
fn linked_file_names_the_file_of_the_commit_a_link_reaches() {
    let files = ["root.rs", "src/a.rs", "src/deep/b.rs"];
    #[rustfmt::skip]
    let rows: [(&str, &str, &[(&str, &str)], Option<&str>); 14] = [
        ("a file beside the link", "link.rs", &[("link.rs", "root.rs")], Some("root.rs")),
        ("a file beside a link in a folder", "src/link.rs", &[("src/link.rs", "a.rs")], Some("src/a.rs")),
        ("a file above the link", "src/link.rs", &[("src/link.rs", "../root.rs")], Some("root.rs")),
        ("current and empty parts", "link.rs", &[("link.rs", "./src//a.rs")], Some("src/a.rs")),
        ("a link to a link", "one.rs", &[("one.rs", "two.rs"), ("two.rs", "root.rs")], Some("root.rs")),
        ("through a link to a folder", "link.rs", &[("dir", "src/deep"), ("link.rs", "dir/b.rs")], Some("src/deep/b.rs")),
        ("a parent part after a link to a folder", "link.rs", &[("dir", "src/deep"), ("link.rs", "dir/../a.rs")], Some("src/a.rs")),
        ("a folder", "link.rs", &[("link.rs", "src")], None),
        ("nothing in the commit", "link.rs", &[("link.rs", "gone.rs")], None),
        ("an absolute path", "link.rs", &[("link.rs", "/root.rs")], None),
        ("a path above the top of the commit", "link.rs", &[("link.rs", "../root.rs")], None),
        ("a path that leaves the commit and names it again", "link.rs", &[("link.rs", "../repo/root.rs")], None),
        ("itself", "link.rs", &[("link.rs", "link.rs")], None),
        ("two links in a circle", "one.rs", &[("one.rs", "two.rs"), ("two.rs", "one.rs")], None),
    ];
    for (row, link, texts, expected) in rows {
        let texts: BTreeMap<String, String> =
            texts.iter().map(|(path, text)| (path.to_string(), text.to_string())).collect();
        assert_eq!(linked_file(link, &texts, &|path| files.contains(&path)).as_deref(), expected, "{row}");
    }
}
