use crate::done::vcs::{read_site_classes, SiteClass};

fn class(path: &str, needle: &str, class: &str, why: &str) -> SiteClass {
    SiteClass { path: path.into(), needle: needle.into(), class: class.into(), why: why.into() }
}

fn zut_read_site_classes() {
    for (case, text, want) in [
        ("rows, with comments and blanks skipped", "# header\n\na.rs\tname == \".git\"\tname-filter\tskips .git\n  \nb.rs\tx\tname-filter\ty\n",
            Ok(vec![class("a.rs", "name == \".git\"", "name-filter", "skips .git"), class("b.rs", "x", "name-filter", "y")])),
        ("empty text", "", Ok(vec![])),
        ("three fields", "# h\na.rs\tx\tname-filter\n", Err("line 2: 3 tab-separated fields, want 4: a.rs\tx\tname-filter".to_string())),
        ("five fields", "a\tb\tc\td\te", Err("line 1: 5 tab-separated fields, want 4: a\tb\tc\td\te".to_string())),
    ] {
        assert_eq!(read_site_classes(text), want, "{case}");
    }
}

case_table! {
    zut_read_site_classes,
}
