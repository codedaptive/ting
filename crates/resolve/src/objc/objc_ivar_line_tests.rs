// codechi:test rit
//! One line of an ivar block (fork name-matcher.ts:8558-8567).

use std::collections::HashMap;

use super::objc_ivar_line::objc_ivar_line;
use super::objc_member_scan::ObjcMemberScan;
use super::objc_scan_state::ObjcScanState;

fn scan(in_interface: bool, category: Option<&str>) -> ObjcMemberScan {
    let mut s = ObjcMemberScan {
        class: Some("S".into()),
        in_interface,
        category: category.map(str::to_string),
        state: ObjcScanState::Ivars,
        ..ObjcMemberScan::default()
    };
    s.tables.insert("S".into(), Default::default());
    s
}

fn map(list: &[(&str, &str)]) -> HashMap<String, String> {
    list.iter().map(|(k, v)| ((*k).into(), (*v).into())).collect()
}

#[test]
fn zut_the_block_stays_open_until_its_braces_close() {
    let mut s = scan(true, None);
    objc_ivar_line(&mut s, "{");
    assert_eq!((s.depth, s.state), (1, ObjcScanState::Ivars));
    objc_ivar_line(&mut s, "  struct { int x; } inner;");
    assert_eq!((s.depth, s.state), (1, ObjcScanState::Ivars));
    objc_ivar_line(&mut s, "}");
    assert_eq!((s.depth, s.state), (0, ObjcScanState::Body));
}

#[test]
fn zut_an_interface_s_own_block_is_public_and_the_first_name_stands() {
    let mut s = scan(true, None);
    objc_ivar_line(&mut s, "{ OFDictionary *_headers;");
    objc_ivar_line(&mut s, "  OFString *_headers;");
    assert_eq!(s.tables["S"].ivars, map(&[("_headers", "OFDictionary")]));
    assert!(s.tables["S"].own_ivars.is_empty());
}

#[test]
fn zut_an_extension_s_or_an_implementation_s_block_is_own() {
    for mut s in [scan(true, Some("")), scan(false, None)] {
        objc_ivar_line(&mut s, "{ OFArray *_a; } OFString *_b;");
        assert_eq!(s.tables["S"].own_ivars, map(&[("_a", "OFArray")]));
        assert!(s.tables["S"].ivars.is_empty());
        assert_eq!(s.state, ObjcScanState::Body);
    }
}
