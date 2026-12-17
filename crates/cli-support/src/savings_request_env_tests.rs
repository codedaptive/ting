// codechi:test zit
use super::savings_request_env;
use shared::test_support::TempDir;
use std::collections::BTreeMap;
use std::fs;

#[test]
fn forwards_only_set_savings_variables_and_warns_once() {
    let tmp = TempDir::new("savings-request");
    fs::create_dir(tmp.join("ccting")).unwrap();
    fs::write(tmp.join("ccting/config.toml"), "unknown=true").unwrap();
    let settings = BTreeMap::from([
        ("CODETEAM_SESSION".to_string(), "abc".to_string()),
        ("CCTING_TOKENS_SAVED".into(), "1".into()),
        ("HOME".into(), String::new()),
        ("XDG_CONFIG_HOME".into(), tmp.path.display().to_string()),
    ]);
    for (expected, warning) in [
        (BTreeMap::new(), ""),
        (settings, "ccting: ignoring ~/.config/ccting/config.toml: unknown key unknown\n"),
    ] {
        let mut env = expected.clone();
        env.insert("OTHER".into(), "private".into());
        let mut err = Vec::new();
        assert_eq!(savings_request_env(&|key| env.get(key).cloned(), &mut err), expected);
        assert_eq!(err, warning.as_bytes());
    }
}
