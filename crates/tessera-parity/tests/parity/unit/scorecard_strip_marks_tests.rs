use crate::scorecard::strip_marks;

fn zut_strip_marks() {
    for (case, input, want) in [
        ("none", "entry", ("entry", None, false)),
        ("name", "entry [name only]", ("entry", None, true)),
        ("confidence", "entry [low confidence 0.7]", ("entry", Some(0.7), false)),
        ("uncertain", "entry [reached only through uncertain edges]", ("entry", None, false)),
        ("both", "entry [name only] [low confidence 0.7]", ("entry", Some(0.7), true)),
        ("all", "entry [name only] [low confidence 0.7] [reached only through uncertain edges]", ("entry", Some(0.7), true)),
    ] {
        assert_eq!(strip_marks(input), (want.0.to_string(), want.1, want.2), "{case}");
    }
}

case_table! {
    zut_strip_marks,
}
