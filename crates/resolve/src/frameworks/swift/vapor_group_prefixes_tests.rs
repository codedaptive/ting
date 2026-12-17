// codechi:test zut
use super::vapor_group_prefixes::vapor_group_prefixes;

#[test]
fn zut_regex_once_u1_group_boundaries_unicode_and_multiline() {
    let groups = vapor_group_prefixes("outlet bad = routes.grouped(\"bad\"); élet api = routes.grouped(\n\"api\")\napi.group(\"v1\") {\n v1 in");
    assert_eq!(groups.len(), 2);
    assert_eq!(groups.get("api").map(String::as_str), Some("/api"));
    assert_eq!(groups.get("v1").map(String::as_str), Some("/api/v1"));
}

#[test]
fn zut_grouped_variables_then_group_closures_extend_their_existing_prefixes() {
    let groups = vapor_group_prefixes("let api = routes.grouped(\"api\")\nlet users = api.grouped(\"users\")\nusers.group(\":id\") { user in user.get(use: show) }");
    assert_eq!(groups.get("api").map(String::as_str), Some("/api"));
    assert_eq!(groups.get("users").map(String::as_str), Some("/api/users"));
    assert_eq!(
        groups.get("user").map(String::as_str),
        Some("/api/users/:id")
    );
    assert!(vapor_group_prefixes("let tödos = routes.grouped(\"x\")").is_empty());
}
