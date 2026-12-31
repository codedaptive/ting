// codechi:test zit
use super::{python_expr_scan, PythonExprOpen};

// Fork name-matcher.ts:27936-27963.
#[test]
fn zut_expr_scan_shapes_nested_calls_and_literals() {
    assert_eq!(python_expr_scan("Client(a, f(b))"), (Some("Client()".into()), PythonExprOpen::Closed));
    assert_eq!(python_expr_scan("Pool().acquire()"), (Some("Pool().acquire()".into()), PythonExprOpen::Closed));
    assert_eq!(python_expr_scan("r'abc'"), (Some("S".into()), PythonExprOpen::Closed));
}

#[test]
fn zut_expr_scan_distinguishes_repairable_and_broken() {
    for text in ["Client(", "'''unfinished", "value \\"] {
        assert_eq!(python_expr_scan(text), (None, PythonExprOpen::Continues), "{text}");
    }
    for text in ["'unfinished", "value)"] {
        assert_eq!(python_expr_scan(text), (None, PythonExprOpen::Broken), "{text}");
    }
}
