// codechi:test zut
use super::go_result_text;

#[test]
fn reads_the_wanted_result() {
    // Fork name-matcher.ts:27330-27360.
    let rows = [
        ("(value int) CardDo", 0, Some("CardDo")),
        ("(ctx context.Context) (*Response, error)", 0, Some("*Response")),
        ("(ctx context.Context) (*Response, error)", 1, Some("error")),
        ("() (n int, err error)", 0, Some("int")),
        ("() (n int, err error)", 1, Some("error")),
        ("() (a, b T)", 0, Some("T")),
        ("() (f func() error)", 0, Some("func() error")),
        ("() (func() error, bool)", 0, Some("func() error")),
        ("() (chan int)", 0, Some("chan int")),
        ("(x int)", 0, None),
        ("(x int) T", 1, None),
        ("(x int) (T, error)", 2, None),
        ("x int", 0, None),
        ("(x int", 0, None),
    ];
    for (signature, result, want) in rows {
        assert_eq!(go_result_text(signature, result), want, "{signature:?} #{result}");
    }
}
