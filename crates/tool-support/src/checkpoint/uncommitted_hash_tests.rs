// codechi:test zut
use super::uncommitted_hash::uncommitted_hash;
use ::ccvcslib::{PathContent, UncommittedPath};

macro_rules! hash_cases {
    ($( $name:ident: $entries:expr => $expected:expr ),+ $(,)?) => {
        $(
            #[test]
            fn $name() {
                assert_eq!(uncommitted_hash(&$entries), $expected);
            }
        )+
    };
}

hash_cases! {
    // Input: c.rs\0submodule\nb.rs\00000000000000000000000000000000000000000\na.rs\0aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\n
    zut_hash_given_order_and_content_kinds: vec![
        UncommittedPath { path: b"c.rs".to_vec(), content: PathContent::Folder },
        UncommittedPath { path: b"b.rs".to_vec(), content: PathContent::Missing },
        UncommittedPath { path: b"a.rs".to_vec(), content: PathContent::Id("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".into()) },
    ] => "301cde28b741a7c1f0ad638143f7e1c69ceb7974fab9a3fb2c39f747b1bcd53b",
    // Input: \xff.rs\0aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\n
    zut_hash_non_utf8_path: vec![
        UncommittedPath { path: b"\xff.rs".to_vec(), content: PathContent::Id("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".into()) },
    ] => "7012faa7652be8c25c06da7dc3e243f8374d2c6a41167f9377529f02340ec5af",
    // Input: ～\0aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\n😀\0bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\n
    zut_hash_unicode_paths_in_given_order: vec![
        UncommittedPath { path: "～".as_bytes().to_vec(), content: PathContent::Id("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".into()) },
        UncommittedPath { path: "😀".as_bytes().to_vec(), content: PathContent::Id("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb".into()) },
    ] => "bbf3594ab8c9fc02125590fef2da21cb6a2f3f4c81b738fedd3e119af36fc564",
}
