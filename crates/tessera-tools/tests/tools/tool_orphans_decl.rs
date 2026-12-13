use ::tool_orphans::parse::{parse_rust, Decl};

fn rit_rust_decl_uses_zero_based_row_and_utf8_byte_column() {
    let parsed = parse_rust("\n/* é */ #[test] fn located() {}\n").unwrap();
    assert_eq!(
        parsed.decls_at(1, Some(17), "located"),
        vec![&Decl {
            row: 1,
            col: 17,
            name: "located".into(),
            test: true,
            main: false,
            type_path: None,
            extension: false,
            requirements: None,
        }]
    );
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        rit_rust_decl_uses_zero_based_row_and_utf8_byte_column,
    );
}
