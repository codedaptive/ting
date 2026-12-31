// codechi:test zit
use super::frame::Frame;
use super::mode::Mode;

#[test]
fn a_new_frame_has_no_braces_open() {
    // 4fdda779 jsx-code.ts:231: `{ mode: 'tag', braces: 0, name }`.
    let frame = Frame::new(Mode::Tag, (1, 3));
    assert!(frame.mode == Mode::Tag);
    assert_eq!(frame.braces, 0);
    assert_eq!(frame.name, (1, 3));
}
