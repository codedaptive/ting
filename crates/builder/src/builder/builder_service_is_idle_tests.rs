// codechi:test zit
use super::builder_test_support::{default_key, service};
use super::hold::Hold;

#[test]
fn open_holds_prevent_idle_exit() {
    let (service, _recorded) = service("service-idle");
    assert!(service.is_idle());
    let key = default_key("/held");
    service.shared.lock().holds.insert(key.clone(), Hold::opening(1));
    assert!(!service.is_idle());
    service.shared.lock().holds.get_mut(&key).unwrap().closed = true;
    assert!(service.is_idle());
}
