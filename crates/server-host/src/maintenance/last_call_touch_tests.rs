// codechi:test zit
use super::LastCall;

#[test]
fn touch_only_moves_forward() {
    let call = LastCall::new(100);
    assert_eq!(call.at(), 100);
    call.touch(200);
    call.touch(150);
    assert_eq!(call.at(), 200);
}
