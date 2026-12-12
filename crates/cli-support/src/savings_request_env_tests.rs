use super::savings_request_env;
use shared::test_support::TempDir;
use std::collections::BTreeMap;
use std::fs;

#[test]
fn forwards_only_set_savings_variables_and_warns_once() {
    let tmp = TempDir::new("savings-request");
    fs::create_dir(tmp.join("ccting")).unwrap();
    fs::write(tmp.join("ccting/config.toml"), "unknown=true").unwrap();
    let home = tmp.join("h");
    let config = tmp.path.display().to_string();
    for (vars, home, expected, warning) in [
        (BTreeMap::new(), None, BTreeMap::new(), ""),
        (
            BTreeMap::from([
                ("CODETEAM_SESSION", "abc"),
                ("CCTING_TOKENS_SAVED", "1"),
                ("XDG_CONFIG_HOME", config.as_str()),
                ("OTHER", "private"),
                ("HOME", "/raw"),
            ]),
            Some(home.as_path()),
            BTreeMap::from([
                ("CODETEAM_SESSION".into(), "abc".into()),
                ("CCTING_TOKENS_SAVED".into(), "1".into()),
                ("XDG_CONFIG_HOME".into(), config.clone()),
                ("HOME".into(), home.display().to_string()),
            ]),
            "ccting: ignoring ~/.config/ccting/config.toml: unknown key unknown\n",
        ),
    ] {
        let mut err = Vec::new();
        let env = |key: &str| vars.get(key).copied().map(String::from);
        assert_eq!(savings_request_env(&env, home, &mut err), expected, "{vars:?}");
        assert_eq!(err, warning.as_bytes(), "{vars:?}");
    }
}
