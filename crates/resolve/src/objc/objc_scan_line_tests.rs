// codechi:test rit
//! One line of a file's member scan: heads, `@end`, and where each line goes (fork name-matcher.ts:8524-8584).

use std::collections::HashMap;

use super::objc_member_scan::ObjcMemberScan;
use super::objc_scan_line::objc_scan_line;
use super::objc_scan_state::ObjcScanState;

fn run(lines: &[&str]) -> ObjcMemberScan {
    let mut s = ObjcMemberScan::default();
    for line in lines {
        objc_scan_line(&mut s, line);
    }
    s
}

fn map(list: &[(&str, &str)]) -> HashMap<String, String> {
    list.iter().map(|(k, v)| ((*k).into(), (*v).into())).collect()
}

mod integration {
    use super::*;

    #[test]
    fn zit_a_head_starts_a_class_and_end_closes_it() {
        let s = run(&["@interface Foo (Extras)"]);
        assert_eq!(s.class.as_deref(), Some("Foo"));
        assert_eq!(s.category.as_deref(), Some("Extras"));
        assert!(s.in_interface);
        assert_eq!(s.state, ObjcScanState::Head);
        let s = run(&["@implementation Foo", "@end"]);
        assert_eq!(s.class, None);
        assert!(s.tables.contains_key("Foo"));
    }

    #[test]
    fn zit_a_line_outside_any_class_is_passed_over() {
        let s = run(&["OFArray *_global;", "@property (copy) OFArray *stray;", "@synthesize a = b;"]);
        assert!(s.tables.is_empty());
    }

    #[test]
    fn zit_an_ivar_block_on_the_head_s_line_then_synthesize_in_an_implementation() {
        let s = run(&["@implementation S {", "  OFArray *_a; // note", "}", "@synthesize a = _a; // x = y;"]);
        let t = &s.tables["S"];
        assert_eq!(t.own_ivars, map(&[("_a", "OFArray")]));
        assert_eq!(t.synthesized, map(&[("_a", "a")]));
        assert_eq!(s.state, ObjcScanState::Body);
    }

    #[test]
    fn zit_an_interface_body_line_goes_to_its_properties_never_to_synthesize() {
        let s = run(&["@interface S : R", "@property (copy) OFArray *a;", "@synthesize a = _a;"]);
        assert_eq!(s.tables["S"].properties.len(), 1);
        assert!(s.tables["S"].synthesized.is_empty());
    }

    #[test]
    fn zit_a_second_head_of_the_same_class_keeps_its_table() {
        let s = run(&["@interface S : R", "@property (copy) OFArray *a;", "@end", "@interface S (X)", "@property (copy) OFString *b;", "@end"]);
        assert_eq!(s.tables.len(), 1);
        assert_eq!(s.tables["S"].properties.len(), 2);
    }
}
