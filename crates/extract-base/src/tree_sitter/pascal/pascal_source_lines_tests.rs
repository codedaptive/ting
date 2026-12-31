// codechi:test zit
use super::pascal_probe_tests_support::with_pascal;

// `source.split(/\r?\n/)`: a `\r` before a `\n` goes, a lone `\r` stays, a final `\n` leaves an empty line.
#[test]
fn splits_as_javascript_splits_on_cr_lf() {
    let lines = with_pascal("program P;\r\nbegin\r end.\n", |ctx, _| ctx.pascal_source_lines().to_vec());
    assert_eq!(lines, ["program P;", "begin\r end.", ""]);
}
