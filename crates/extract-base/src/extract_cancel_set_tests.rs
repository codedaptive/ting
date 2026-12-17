// codechi:test zit
use crate::ExtractCancel;

#[test]
fn set_marks_the_token() {
    let cancel = ExtractCancel::new();
    cancel.set();
    assert!(cancel.is_set());
}

#[test]
fn setting_a_clone_marks_the_original() {
    let original = ExtractCancel::new();
    let clone = original.clone();
    clone.set();
    assert!(original.is_set());
}

#[test]
fn setting_the_original_marks_its_clone() {
    let original = ExtractCancel::new();
    let clone = original.clone();
    original.set();
    assert!(clone.is_set());
}
