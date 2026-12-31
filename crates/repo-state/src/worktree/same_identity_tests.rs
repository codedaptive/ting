// codechi:test zit
use super::directory_identity::DirectoryIdentity;
use super::same_identity::same_identity;

#[test]
fn same_identity_compares_by_variant() {
    let inode = |dev, ino| DirectoryIdentity::Inode { dev, ino };
    let path = |p: &str| DirectoryIdentity::Path(p.to_owned());
    let rows = [
        ("same device and inode", inode(1, 42), inode(1, 42), true),
        ("same inode on another device", inode(1, 42), inode(2, 42), false),
        ("another inode", inode(1, 42), inode(1, 43), false),
        ("paths differing only in case", path("C:\\Repo\\WT"), path("c:\\repo\\wt"), true),
        ("different paths", path("C:\\Repo\\WT"), path("C:\\Repo\\Other"), false),
        ("inode against path", inode(1, 42), path("C:\\Repo\\WT"), false),
    ];
    for (case, a, b, expected) in rows {
        assert_eq!(same_identity(&a, &b), expected, "{case}");
    }
}
