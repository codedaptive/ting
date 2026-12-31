// codechi:test zut
use super::js_keyword_sites::js_keyword_sites;

/// Fork name-matcher.ts:13994: a keyword with no `\w` before it and `\s` after it; the offsets of the keyword and of
/// the end of its whitespace. `$` is not `\w`, so `$let` is a site.
#[test]
fn zut_js_keyword_sites_finds_keywords() {
    let rows: [(&str, &[(usize, usize)]); 2] = [
        ("const a; xconst b; let\tc; var\nd; constx", &[(0, 6), (19, 23), (26, 30)]),
        ("$let  y", &[(1, 6)]),
    ];
    for (source, expected) in rows {
        let sites: Vec<_> = js_keyword_sites(source, &["const", "let", "var"]).collect();
        assert_eq!(sites, expected, "{source}");
    }
}
