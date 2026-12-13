use resolve_framework_api::FrameworkResolver;
use resolve_framework_swift::VaporFramework;

#[test]
fn regex_once_u1_claims_entire_input_not_a_line_or_partial_name() {
    for name in ["A.B@go\n", "prefix A.B@go", "A.B@go suffix", "A.B@go\nC@run"] {
        assert!(!VaporFramework.claims_reference(name), "{name:?}");
    }
    assert!(VaporFramework.claims_reference("_A.B2@go_2"));
}

#[test]
fn only_ascii_encoded_handlers_are_claimed() {
    for name in ["@index", "Type@method", "API.Type@method"] {
        assert!(VaporFramework.claims_reference(name), "{name}");
    }
    for name in [
        "index",
        "Type.method",
        "Type@",
        "Åpi@method",
        "Type@méthod",
        "API..Type@method",
    ] {
        assert!(!VaporFramework.claims_reference(name), "{name}");
    }
}
