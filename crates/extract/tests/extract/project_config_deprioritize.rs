// codechi:test rit
//! `ccting.json` `deprioritize`, the parsing half (the fork's `deprioritize-config.test.ts`): gitignore-style patterns
//! kept verbatim and trimmed, invalid entries dropped, other keys left alone. The ranking half (search and explore
//! scores) is not in this lane and is not here.

use serde_json::json;
use ::source_files::load_deprioritize_patterns;
use ::source_files::test_support::strings;

use crate::discovery_support::temp_tree;
use crate::project_config_support::write_json;

#[test]
fn deprioritize_defaults_to_empty_with_no_config_file() {
    let dir = temp_tree("deprio-default");
    assert!(load_deprioritize_patterns(&dir.root).is_empty());
}

#[test]
fn deprioritize_keeps_gitignore_style_patterns_verbatim_and_trimmed() {
    let dir = temp_tree("deprio-verbatim");
    write_json(&dir.root, &json!({"deprioritize": ["optional-skills/", "  tools/gen  ", "vendor/**"]}));
    assert_eq!(load_deprioritize_patterns(&dir.root), strings(&["optional-skills/", "tools/gen", "vendor/**"]));
}

#[test]
fn deprioritize_warns_and_skips_a_non_array_value_instead_of_throwing() {
    let dir = temp_tree("deprio-nonarray");
    write_json(&dir.root, &json!({"deprioritize": "optional-skills/"}));
    assert!(load_deprioritize_patterns(&dir.root).is_empty());
}

#[test]
fn deprioritize_drops_blank_and_non_string_entries_and_keeps_the_rest() {
    let dir = temp_tree("deprio-entries");
    write_json(&dir.root, &json!({"deprioritize": ["optional-skills/", "", 42, "   ", "scripts/"]}));
    assert_eq!(load_deprioritize_patterns(&dir.root), strings(&["optional-skills/", "scripts/"]));
}

#[test]
fn deprioritize_does_not_disturb_the_other_config_keys() {
    let dir = temp_tree("deprio-other-keys");
    write_json(&dir.root, &json!({"deprioritize": ["optional-skills/"], "exclude": ["static/"]}));
    assert_eq!(load_deprioritize_patterns(&dir.root), strings(&["optional-skills/"]));
}
