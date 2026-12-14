use tool_blast_radius::{dir_label, hub_label, parent_dir, short_label};

#[test]
fn directory_labels_keep_the_separator_until_the_root() {
    let directory = dir_label("src/api/a.rs");
    assert_eq!(directory, "src/api/");
    let parent = parent_dir(&directory);
    assert_eq!(parent, "src/");
    assert_eq!(parent_dir(&parent), "");
    assert_eq!(dir_label("main.rs"), "(root)");
}

#[test]
fn the_first_nonempty_hub_name_is_shortened_before_falling_back_to_the_directory() {
    assert_eq!(
        hub_label(&[String::new(), "Concepts:  Cache  ".into()], "src/"),
        "Cache"
    );
    assert_eq!(hub_label(&[String::new()], "src/"), "src/");
    for (label, expected) in [
        ("Cache lookup with a rather long description", "Cache lookup"),
        ("abcdefghijklmnopqrstuvwxyz abcdefghijk", "abcdefghijklmnopqrstuvwxyz…"),
        ("abcdefghijklmnopqrstuvwxyz123456789", "abcdefghijklmnopqrstuvwxyz1234…"),
    ] {
        assert_eq!(short_label(label), expected);
    }
}

#[test]
fn test_signal_words() {
    use tool_blast_radius::AreaTests::*;
    assert_eq!([Changed, Stale, Untested, Na].map(|test| test.as_str()), ["changed", "stale", "none", "na"]);
}
