// codechi:test zut
use super::format_symbol_not_found;

#[test]
fn zut_format_symbol_not_found() {
    let rows: [(&str, &str, &[&str], &str); 4] = [
        ("no other name", "parse", &[], "Symbol \"parse\" not found in the index"),
        ("the symbol itself is never a suggestion", "parse", &["parse", "parse"], "Symbol \"parse\" not found in the index"),
        (
            "up to three distinct others, first seen order",
            "pars",
            &["parse", "parser", "parse", "pars", "parseAll", "parseOne"],
            "Symbol \"pars\" not found in the index — did you mean: parse, parser, parseAll?",
        ),
        ("one other", "x", &["xy"], "Symbol \"x\" not found in the index — did you mean: xy?"),
    ];
    for (case, symbol, names, expected) in rows {
        let names: Vec<String> = names.iter().map(|s| s.to_string()).collect();
        assert_eq!(format_symbol_not_found(symbol, &names), expected, "{case}");
    }
}
