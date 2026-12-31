// codechi:test zut
use super::VueTemplateCall;

#[test]
fn compares_by_name_and_offset() {
    let call = VueTemplateCall { name: "useBar".into(), offset: 12 };
    assert_eq!(call.clone(), call);
    assert_ne!(VueTemplateCall { offset: 13, ..call.clone() }, call);
}
