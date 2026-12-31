// codechi:test zut
use super::file_filter_note_text::file_filter_note_text;

#[test]
fn zut_file_filter_note_text_names_the_symbol_and_file() {
    let rows = [
        ("simple", "run", "x.rs", "no definition of \"run\" matches file \"x.rs\" — showing all definitions instead."),
        ("path with spaces", "Foo::bar", "src/a b.rs", "no definition of \"Foo::bar\" matches file \"src/a b.rs\" — showing all definitions instead."),
    ];
    for (name, symbol, file, expected) in rows {
        assert_eq!(file_filter_note_text(symbol, file), expected, "{name}");
    }
}
