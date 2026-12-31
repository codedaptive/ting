// codechi:test zut
use super::MacroCall;

#[test]
fn compares_by_value() {
    let call = MacroCall { name: "M".into(), at: 0, end: 4, args: vec![vec![120]] };
    assert_eq!(call.clone(), call);
    assert_ne!(call, MacroCall { args: Vec::new(), ..call.clone() });
}
