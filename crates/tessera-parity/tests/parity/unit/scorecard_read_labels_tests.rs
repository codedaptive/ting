use crate::scorecard::LabelRow;
use crate::scorecard::LabelSet;
use crate::scorecard::read_labels;

fn zut_read_labels() {
    for (kind, text) in [
        ("ambiguous", "# example ex; language rust; kind ambiguous"),
        ("dynamic", "# example ex; language rust; kind dynamic"),
        ("generated", "# example ex; language rust; kind generated"),
        ("incomplete", "# example ex; language rust; kind incomplete"),
        ("plain", "# example ex; language rust; kind plain"),
    ] {
        assert_eq!(read_labels(text).unwrap(), LabelSet { example: "ex".into(), language: "rust".into(), kind: kind.into(), rows: vec![] }, "{kind}");
    }
    for (case, text, want) in [
        ("rows and comments", "\n# example ex; language rust; kind plain\n# note\nx\tdef\tfoo\ta.rs\t12\nx\treasons:reach\tdynamic\t-\t-\n", vec![
            LabelRow { id: "x".into(), answer: "def".into(), symbol: "foo".into(), file: "a.rs".into(), line: Some(12) },
            LabelRow { id: "x".into(), answer: "reasons:reach".into(), symbol: "dynamic".into(), file: "-".into(), line: None },
        ]),
        ("callers", "# example ex; language rust; kind plain\nx\tcallers\ta\ta.rs\t1\n", vec![
            LabelRow { id: "x".into(), answer: "callers".into(), symbol: "a".into(), file: "a.rs".into(), line: Some(1) },
        ]),
        ("callees", "# example ex; language rust; kind plain\nx\tcallees\tb\tb.rs\t2\n", vec![
            LabelRow { id: "x".into(), answer: "callees".into(), symbol: "b".into(), file: "b.rs".into(), line: Some(2) },
        ]),
        ("reach", "# example ex; language rust; kind plain\nx\treach\tc\tc.rs\t3\n", vec![
            LabelRow { id: "x".into(), answer: "reach".into(), symbol: "c".into(), file: "c.rs".into(), line: Some(3) },
        ]),
    ] {
        assert_eq!(read_labels(text).unwrap().rows, want, "{case}");
    }
    for (case, text, line) in [
        ("missing header", "", None),
        ("malformed header", "# example ex; language rust", None),
        ("unknown kind", "# example ex; language rust; kind other", None),
        ("field count", "# example ex; language rust; kind plain\n\nx\tdef\tfoo\ta.rs", Some("labels line 3:")),
        ("answer", "# example ex; language rust; kind plain\nx\tbad\tfoo\ta.rs\t1", Some("labels line 2:")),
        ("line", "# example ex; language rust; kind plain\nx\tdef\tfoo\ta.rs\tno", Some("labels line 2:")),
    ] {
        let error = read_labels(text).unwrap_err();
        if let Some(line) = line { assert!(error.contains(line), "{case}: {error}"); }
    }
}

case_table! {
    zut_read_labels,
}
