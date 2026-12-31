// codechi:test zut
use crate::commander_help_item::commander_help_item;

#[test]
fn zut_short_description_stays_on_the_first_line() {
    assert_eq!(
        commander_help_item("sync [options] [path]", 34, "Sync changes since last index"),
        "  sync [options] [path]               Sync changes since last index\n"
    );
}

#[test]
fn zut_description_exactly_filling_box_stays_on_one_line() {
    assert_eq!(
        commander_help_item("files [options]", 34, "Show project file structure from the index"),
        "  files [options]                     Show project file structure from the index\n"
    );
}

#[test]
fn zut_long_description_wraps_at_spaces_and_indents_continuation() {
    assert_eq!(
        commander_help_item(
            "init [options] [path]",
            34,
            "Initialize Ting in a project directory and build the initial index",
        ),
        concat!(
            "  init [options] [path]               Initialize Ting in a project directory and\n",
            "                                      build the initial index\n",
        )
    );
}

#[test]
fn zut_hyphenated_words_are_not_split() {
    assert_eq!(
        commander_help_item(
            "suspects [options]",
            34,
            "List call edges the resolver bound by name only (std-collision (Rust and Swift), missing-import, several-definitions, low-confidence)",
        ),
        concat!(
            "  suspects [options]                  List call edges the resolver bound by name\n",
            "                                      only (std-collision (Rust and Swift),\n",
            "                                      missing-import, several-definitions,\n",
            "                                      low-confidence)\n",
        )
    );
}

#[test]
fn zut_smaller_term_width_gives_a_wider_description_box() {
    assert_eq!(
        commander_help_item(
            "small",
            10,
            "abcdefghij abcdefghij abcdefghij abcdefghij abcdefghij abcdefghij end",
        ),
        concat!(
            "  small       abcdefghij abcdefghij abcdefghij abcdefghij abcdefghij abcdefghij\n",
            "              end\n",
        )
    );
}
