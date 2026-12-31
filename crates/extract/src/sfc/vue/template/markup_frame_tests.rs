// codechi:test zut
use super::MarkupFrame;

#[test]
fn compares_by_every_field() {
    let frame = MarkupFrame { tag: "li".into(), locals: Some(["item".to_string()].into()), pre: false };
    assert_eq!(frame.clone(), frame);
    assert_ne!(MarkupFrame { locals: None, ..frame.clone() }, frame);
}
