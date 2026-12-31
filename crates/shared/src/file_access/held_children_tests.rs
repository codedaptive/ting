// codechi:test zut
use super::held_children::held_children;

#[test]
fn merges_by_full_child_path() {
    for (label, rel, selected, expected) in [
        ("root", &b""[..], &b"a"[..], vec![&b"a"[..], &b"b"[..]]),
        ("nested", &b"dir"[..], &b"dir/b"[..], vec![&b"b"[..], &b"a"[..]]),
        ("none held", &b"dir"[..], &b"other"[..], vec![&b"a"[..], &b"b"[..]]),
    ] {
        let held = vec![&b"b"[..], &b"a"[..]];
        let left = vec![&b"a"[..], &b"b"[..]];
        let actual = held_children(rel, held, left, |name| name, |path| path == selected);
        assert_eq!(actual, expected, "{label}");
    }
}
