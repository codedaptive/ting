// codechi:test zut
//! `EdgeKind` against the kernel's wire contract and its own text form.

use super::EdgeKind;

#[test]
fn every_kind_parses_back() {
    for kind in EdgeKind::ALL {
        assert_eq!(kind.as_str().parse::<EdgeKind>(), Ok(*kind));
    }
    assert_eq!("type_of".parse::<EdgeKind>(), Ok(EdgeKind::TypeOf));
}
