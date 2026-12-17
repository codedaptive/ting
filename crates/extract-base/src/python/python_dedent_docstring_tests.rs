// codechi:test zut
// Fork 4fdda779 languages/python.ts:89-115: dedentDocstring.
use super::python_dedent_docstring::python_dedent_docstring;

#[test]
fn zut_dedent_docstring_follows_pep_257() {
    for (raw, expected) in [
        ("Summary.", "Summary."),
        ("\n    Summary.\n\n    Details here.\n    ", "Summary.\n\nDetails here."),
        ("First\r\n    second\r    third", "First\nsecond\nthird"),
        ("First\n\tTabbed\n        eight", "First\nTabbed\neight"),
        ("First\n  \tTabbed\n    four", "First\n    Tabbed\nfour"),
        ("  First  \n      a\n        b  ", "First\na\n  b"),
        ("x\n  a\n    \n  b", "x\na\n\nb"),
        ("   \n  \n", ""),
    ] {
        assert_eq!(python_dedent_docstring(raw), expected, "{raw:?}");
    }
}
