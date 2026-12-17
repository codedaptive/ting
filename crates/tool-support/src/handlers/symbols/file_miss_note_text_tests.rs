// codechi:test zut
use super::file_miss_note_text::file_miss_note_text;

#[test]
fn zut_file_miss_note_text_names_the_symbol_and_file_for_both_branches() {
    let rows = [
        (
            "inside, simple",
            "run",
            "x.rs",
            false,
            "no definition of \"run\" matches file \"x.rs\" — showing all definitions instead.",
        ),
        (
            "inside, path with spaces",
            "Foo::bar",
            "src/a b.rs",
            false,
            "no definition of \"Foo::bar\" matches file \"src/a b.rs\" — showing all definitions instead.",
        ),
        (
            "outside, simple",
            "run",
            "x.rs",
            true,
            "\"x.rs\" is outside this folder: the folder holds only part of the repository, and its index covers only the folder's paths. Showing all definitions of \"run\" instead.",
        ),
        (
            "outside, path with spaces",
            "Foo::bar",
            "src/a b.rs",
            true,
            "\"src/a b.rs\" is outside this folder: the folder holds only part of the repository, and its index covers only the folder's paths. Showing all definitions of \"Foo::bar\" instead.",
        ),
    ];
    for (name, symbol, file, outside, expected) in rows {
        assert_eq!(file_miss_note_text(symbol, file, outside), expected, "{name}");
    }
}
