// codechi:test zut
use super::written_bare::written_bare;

#[test]
fn a_name_written_outside_a_tag_is_bare() {
    // 4fdda779 callback-synthesizer.ts:2262-2266: `const Content =`, `(Widget) =>`.
    assert!(written_bare("const Content = x; return <Content/>;", "Content"));
    assert!(written_bare("(Widget) => <Widget/>", "Widget"));
}

#[test]
fn tags_and_longer_names_are_not_bare() {
    // 4fdda779 callback-synthesizer.ts:2269-2270.
    assert!(!written_bare("<Content></Content>", "Content"));
    assert!(!written_bare("<ContentBox/> MyContent Content$", "Content"));
}
