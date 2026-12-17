// codechi:test rit
use super::{dart_name_uses, DartCode};
use crate::name_match::ExactNameMemo;

#[test]
fn zut_dart_name_uses_skips_member_names_and_longer_identifiers() {
    let code = DartCode {
        text: "name obj.name name2 $name name\nname".into(),
        line_starts: vec![0, 31],
        parts: vec![],
        part_of: None,
    };
    assert_eq!(&*dart_name_uses(&code, "a.dart", "name", &ExactNameMemo::default()), &[0, 26, 31]);
}

#[test]
fn zut_dart_name_uses_memoizes_each_file_and_name_separately() {
    let code = DartCode { text: "a b a".into(), line_starts: vec![0], parts: vec![], part_of: None };
    let changed = DartCode { text: "b a".into(), line_starts: vec![0], parts: vec![], part_of: None };
    let memo = ExactNameMemo::default();
    assert_eq!(&*dart_name_uses(&code, "one.dart", "a", &memo), &[0, 4]);
    assert_eq!(&*dart_name_uses(&changed, "one.dart", "a", &memo), &[0, 4]);
    assert_eq!(&*dart_name_uses(&changed, "two.dart", "a", &memo), &[2]);
    assert_eq!(&*dart_name_uses(&changed, "one.dart", "b", &memo), &[0]);
}
