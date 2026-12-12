use super::HostSavings;
use shared::test_support::TempDir;
use std::fs;
use std::sync::Arc;

#[test]
fn reads_the_supplied_environment_and_keeps_session_memory() {
    let tmp = TempDir::new("env");
    fs::create_dir_all(tmp.join(".config/ccting")).unwrap();
    fs::write(tmp.join(".config/ccting/config.toml"), "savings_line=false").unwrap();
    let memory = Arc::default();
    for (session, flag, home, env_home, expected) in [
        (None, None, None, None, false),
        (Some("s"), None, None, None, true),
        (None, Some("1"), None, None, true),
        (Some("s"), Some("1"), Some(tmp.path.as_path()), None, false),
        (Some("s"), Some("1"), None, Some(tmp.path.to_str().unwrap()), true),
    ] {
        let env = |name: &str| match name {
            "CODETEAM_SESSION" => session,
            "CCTING_TOKENS_SAVED" => flag,
            "HOME" => env_home,
            _ => None,
        }.map(str::to_owned);
        let host = HostSavings::from_env(
            Some(tmp.path.clone()), &env, home, Arc::clone(&memory), &mut Vec::new(),
        );
        assert_eq!(host.session, session.unwrap_or(""));
        assert_eq!(host.line, expected);
        assert_eq!(host.state_dir.as_ref(), Some(&tmp.path));
        assert!(Arc::ptr_eq(&memory, &host.memory));
    }
}
