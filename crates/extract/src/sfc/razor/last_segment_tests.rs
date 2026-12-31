// codechi:test zut
use super::last_segment;

#[test]
fn keeps_what_follows_the_last_dot() {
    assert_eq!(last_segment(b"App.ViewModels.RegisterModel"), b"RegisterModel");
    assert_eq!(last_segment(b"Foo"), b"Foo");
    assert_eq!(last_segment(b"Foo."), b"");
}
