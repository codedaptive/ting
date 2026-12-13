use crate::done::cold_index::seconds_text;

fn zut_seconds_text() {
    for (case, ms, want) in [
        ("whole and part", 87610, "87.610"),
        ("under a second", 5, "0.005"),
        ("zero", 0, "0.000"),
        ("whole seconds", 41000, "41.000"),
    ] {
        assert_eq!(seconds_text(ms), want, "{case}");
    }
}

case_table! {
    zut_seconds_text,
}
