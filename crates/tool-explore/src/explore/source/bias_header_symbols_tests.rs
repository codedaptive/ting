// codechi:test zit
use super::*;
use ::shared::NodeKind;
#[test]
fn elided_names_lead_more_frequent_filler() {
    let r = bias_header_symbols(
        &["noise(method)".into(), "noise(method)".into()],
        &[ElidedSymbolRef {
            name: "wanted".into(),
            kind: NodeKind::Method.to_string(),
            start_line: 10,
        }],
        1,
    );
    assert_eq!(r.shown, ["wanted(method)"]);
    assert_eq!(r.omitted, 1);
}
