use cli_support_server::effective_home;
use cli_support_server::ServeEnv;
use ::shared::test_support::TempDir;

#[test]
fn zut_injected_home_controls_admission_and_default_state_without_index_or_network_work() {
    let tmp = TempDir::new("cli-effective-home");
    let env = ServeEnv { home: Some(tmp.join("injected")), ..ServeEnv::default() };
    assert_eq!(effective_home(&env), env.home);
    assert_eq!(::shared_paths::sensitive_path::unsafe_index_root_reason(
        env.home.as_deref().unwrap(), effective_home(&env).as_deref()), Some("your home directory"));
    assert!(!tmp.join("injected").exists());
    assert!(!tmp.join("state").exists());
}

mod integration {
    use super::*;

    #[test]
    fn zit_unset_home_uses_the_native_account_for_admission_and_state_without_contacting_a_server() {
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "effective_home_tests::integration::zit_native_home_child", "--nocapture"])
            .env_remove("HOME").env("CCTING_TEST_NATIVE_HOME", "1").output().unwrap();
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        assert!(String::from_utf8_lossy(&output.stdout).contains("1 passed; 0 failed;"));
    }

    #[test]
    fn zit_native_home_child() {
        if std::env::var_os("CCTING_TEST_NATIVE_HOME").is_none() { return; }
        assert!(std::env::var_os("HOME").is_none());
        let env = ServeEnv::default();
        let home = effective_home(&env).expect("the native account has a home directory");
        assert!(home.is_absolute());
        assert_eq!(::shared_paths::sensitive_path::unsafe_index_root_reason(&home, effective_home(&env).as_deref()),
            Some("your home directory"));
    }
}
