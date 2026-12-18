// codechi:test zut
//! `NodeKind` against the kernel's wire contract and its own text form.

use super::NodeKind;

#[test]
fn every_kind_parses_back() {
    for kind in NodeKind::ALL {
        assert_eq!(kind.as_str().parse::<NodeKind>(), Ok(*kind));
    }
    assert!("enum_member".parse::<NodeKind>().is_ok());
    assert!("enumMember".parse::<NodeKind>().is_err());
}
