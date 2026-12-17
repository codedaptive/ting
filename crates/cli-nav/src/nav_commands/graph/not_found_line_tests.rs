// codechi:test rit
//! The not-found answer (`codegraph.ts:366-367,2770` at `4fdda779`): the info glyph painted blue,
//! then the name, with the search's names as suggestions when it has any.

use super::not_found_line;
use ::cli_support::{Glyphs, ANSI_COLORS, UNICODE_GLYPHS as G};

#[test]
fn zut_not_found_line() {
    let painted = Glyphs { colors: ANSI_COLORS, ..G };
    let suggested = ["parseToken".to_string()];
    let rows: [(&str, &str, &[String], &Glyphs, String); 3] = [
        ("no suggestion", "zzzq", &[], &G, format!("{} Symbol \"zzzq\" not found in the index\n", G.info)),
        (
            "a suggestion",
            "parseTok",
            &suggested,
            &G,
            format!("{} Symbol \"parseTok\" not found in the index — did you mean: parseToken?\n", G.info),
        ),
        (
            "painted",
            "zzzq",
            &[],
            &painted,
            format!("\x1b[34m{}\x1b[0m Symbol \"zzzq\" not found in the index\n", G.info),
        ),
    ];
    for (case, symbol, names, glyphs, expected) in rows {
        assert_eq!(not_found_line(symbol, names, glyphs), expected, "{case}");
    }
}
