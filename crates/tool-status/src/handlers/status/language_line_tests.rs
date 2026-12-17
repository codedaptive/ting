// codechi:test zut
use super::language_line::language_line;

#[test]
fn zut_language_line_omits_coverage_when_missing() {
    assert_eq!(language_line("yaml", 12, None), "- yaml: 12");
}

#[test]
fn zut_language_line_omits_coverage_when_all_files_yield_symbols() {
    assert_eq!(language_line("cpp", 1, Some(1)), "- cpp: 1");
}

#[test]
fn zut_language_line_shows_coverage_when_counts_differ() {
    assert_eq!(language_line("c", 2, Some(1)), "- c: 2 (1 with symbols)");
    assert_eq!(language_line("x", 3, Some(0)), "- x: 3 (0 with symbols)");
    assert_eq!(language_line("x", 2, Some(3)), "- x: 2 (3 with symbols)");
}
