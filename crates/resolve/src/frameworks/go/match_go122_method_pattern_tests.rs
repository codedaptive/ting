// codechi:test zut
use super::match_go122_method_pattern::match_go122_method_pattern;

// Fork go.ts:175-178.
#[test]
fn zut_all_go122_methods_are_accepted_for_both_handle_forms() {
    for (path, method) in [
        ("GET /x", "GET"), ("POST /x", "POST"), ("PUT /x", "PUT"),
        ("PATCH /x", "PATCH"), ("DELETE /x", "DELETE"), ("OPTIONS /x", "OPTIONS"),
        ("HEAD /x", "HEAD"), ("CONNECT /x", "CONNECT"), ("TRACE /x", "TRACE"),
    ] {
        for raw in ["Handle", "HandleFunc"] {
            assert_eq!(match_go122_method_pattern(path, raw), Some(method), "{raw} {path}");
        }
    }
}

// Fork go.ts:175-176.
#[test]
fn zut_go122_prefix_is_only_for_handle_forms() {
    for raw in ["Get", "GET", "Post", "handle", "Handlefunc"] {
        assert_eq!(match_go122_method_pattern("GET /x", raw), None, "{raw}");
    }
}

// Fork go.ts:177-178.
#[test]
fn zut_prefix_requires_uppercase_method_whitespace_and_nonspace() {
    for path in ["get /x", " GET /x", "GET/x", "GET ", "GET", "BREW /x"] {
        assert_eq!(match_go122_method_pattern(path, "Handle"), None, "{path}");
    }
    assert_eq!(match_go122_method_pattern("GET\t  /x", "HandleFunc"), Some("GET"));
    assert_eq!(match_go122_method_pattern("GET host/path", "Handle"), Some("GET"));
}
