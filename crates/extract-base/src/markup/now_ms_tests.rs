// codechi:test zut
use super::now_ms;

#[test]
fn is_after_2020_and_does_not_go_back() {
    let first = now_ms();
    assert!(first > 1_577_836_800_000);
    assert!(now_ms() >= first);
}
