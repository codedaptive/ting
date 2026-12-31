// codechi:test zut
use super::file_filter_note::file_filter_note;

#[test]
fn only_a_hint_that_matched_nothing_has_a_note() {
    let rows = [
        ("matched", false, false, ""),
        ("matched, outside", false, true, ""),
        (
            "filtered out",
            true,
            false,
            "\n\n> **Note:** no definition of \"run\" matches file \"x.rs\" — showing all definitions instead.",
        ),
        (
            "filtered out, outside",
            true,
            true,
            "\n\n> **Note:** \"x.rs\" is outside this folder: the folder holds only part of the repository, and its index covers only the folder's paths. Showing all definitions of \"run\" instead.",
        ),
    ];
    for (name, filtered_out, outside, expected) in rows {
        assert_eq!(file_filter_note("run", Some("x.rs"), filtered_out, outside), expected, "{name}");
    }
}
