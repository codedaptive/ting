// codechi:test zut
use super::wraps_component::wraps_component;

#[test]
fn styled_memo_and_forward_ref_of_a_capital_wrap() {
    // 4fdda779 callback-synthesizer.ts:75: `/\b(?:styled|memo|forwardRef)\s*\(\s*[A-Z]/`.
    assert!(wraps_component("const B = styled(ActionButton)`x`;"));
    assert!(wraps_component("memo( Card)"));
    assert!(wraps_component("forwardRef(Render)"));
}

#[test]
fn a_lowercase_argument_or_a_longer_word_does_not() {
    assert!(!wraps_component("forwardRef(render)"));
    assert!(!wraps_component("unmemo(Button)"));
}
