// codechi:test rit
use super::format_project_list::format_project_list;
use ::builder::registry::RegisteredProject;
use ::cli_support::ASCII_GLYPHS;

fn record(root: &str, flags: u32, common_dir: Option<&str>, seed_nonce: Option<&str>) -> RegisteredProject {
    RegisteredProject {
        root: root.into(),
        common_dir: common_dir.map(str::to_string),
        flags,
        registered_at: "2026-01-02T03:04:05.000Z".into(),
        seed_nonce: seed_nonce.map(str::to_string),
    }
}

#[test]
fn zut_empty_json_is_an_object_with_an_empty_projects_array_and_a_newline() {
    assert_eq!(format_project_list(&[], true, &ASCII_GLYPHS), "{\n  \"projects\": []\n}\n");
}

#[test]
fn zut_json_pretty_prints_null_common_dir_and_omits_missing_nonce() {
    let projects = [record("/a", 0, None, None)];
    assert_eq!(format_project_list(&projects, true, &ASCII_GLYPHS), "{\n  \"projects\": [\n    {\n      \"root\": \"/a\",\n      \"commonDir\": null,\n      \"flags\": 0,\n      \"registeredAt\": \"2026-01-02T03:04:05.000Z\"\n    }\n  ]\n}\n");
}

#[test]
fn zut_json_pretty_prints_common_dir_and_seed_nonce() {
    let projects = [record("/a", 3, Some("/repo/.git"), Some("nonce"))];
    assert_eq!(format_project_list(&projects, true, &ASCII_GLYPHS), "{\n  \"projects\": [\n    {\n      \"root\": \"/a\",\n      \"commonDir\": \"/repo/.git\",\n      \"flags\": 3,\n      \"registeredAt\": \"2026-01-02T03:04:05.000Z\",\n      \"seedNonce\": \"nonce\"\n    }\n  ]\n}\n");
}

#[test]
fn zut_empty_text_prints_info_line() {
    assert_eq!(format_project_list(&[], false, &ASCII_GLYPHS), "[i] No registered projects.\n");
}

#[test]
fn zut_text_formats_flag_combinations_and_optional_common_dir() {
    let projects = [
        record("/none", 0, None, None),
        record("/pin", 1, Some("/repo/.git"), None),
        record("/seed", 2, None, Some("nonce")),
        record("/both", 3, Some("/other/.git"), None),
        record("/unknown", 4, None, None),
    ];
    assert_eq!(format_project_list(&projects, false, &ASCII_GLYPHS), "/none  -  registered 2026-01-02T03:04:05.000Z\n/pin  pinned  registered 2026-01-02T03:04:05.000Z  repo /repo/.git\n/seed  seeded  registered 2026-01-02T03:04:05.000Z\n/both  pinned,seeded  registered 2026-01-02T03:04:05.000Z  repo /other/.git\n/unknown  -  registered 2026-01-02T03:04:05.000Z\n");
}
