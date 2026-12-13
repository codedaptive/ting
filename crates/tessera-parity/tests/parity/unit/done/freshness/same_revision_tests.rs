use crate::done::freshness::same_revision;

fn zut_same_revision() {
    let full = "4e076e80da2779acfb84086b17f6173b0df5568e";
    for (case, printed, commit, expected) in [
        ("full against full", full, full, true),
        ("short printed, full commit", "4e076e8", full, true),
        ("full printed, short commit", full, "4e076e80d", true),
        ("another commit", "df3fc82950efc58845d02ebd864e6bc5e9772db9", full, false),
        ("too short to name one commit", "4e07", full, false),
        ("no revision", "no revision", full, false),
    ] {
        assert_eq!(same_revision(printed, commit), expected, "{case}");
    }
}

case_table! {
    zut_same_revision,
}
