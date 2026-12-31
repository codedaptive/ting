// codechi:test zut
//! `ReferenceKind`: an edge kind, or the internal `function_ref`.

use super::{EdgeKind, ReferenceKind};

#[test]
fn every_edge_kind_and_function_ref_round_trip() {
    for kind in EdgeKind::ALL {
        let reference: ReferenceKind = (*kind).into();
        assert_eq!(reference.as_str(), kind.as_str());
        assert_eq!(kind.as_str().parse::<ReferenceKind>(), Ok(reference));
    }
    assert_eq!(
        "function_ref".parse::<ReferenceKind>(),
        Ok(ReferenceKind::FunctionRef)
    );
    assert!("bogus".parse::<ReferenceKind>().is_err());
}

#[test]
fn serde_uses_the_text_form() {
    assert_eq!(
        serde_json::to_string(&ReferenceKind::FunctionRef).unwrap(),
        "\"function_ref\""
    );
    let calls: ReferenceKind = serde_json::from_str("\"calls\"").unwrap();
    assert_eq!(calls, ReferenceKind::Edge(EdgeKind::Calls));
}
