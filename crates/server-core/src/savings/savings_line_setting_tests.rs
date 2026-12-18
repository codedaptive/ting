// codechi:test zit
use super::savings_line_setting;
use shared::test_support::TempDir;
use std::fs;

#[test]
fn chooses_absolute_xdg_then_home_and_warns_once_for_invalid_config() {
    let tmp = TempDir::new("setting");
    let home = Some(tmp.path.as_path());
    let xdg = tmp.path.to_str();
    fs::create_dir_all(tmp.join(".config/ccting")).unwrap();
    fs::write(tmp.join(".config/ccting/config.toml"), "savings_line=true").unwrap();
    let mut warn = Vec::new();
    for (base, user, expected) in [
        (None, None, None), (xdg, home, None), (Some(""), home, Some(true)),
        (Some("relative"), home, Some(true)),
    ] {
        assert_eq!(savings_line_setting(base, user, &mut warn), expected);
    }
    fs::create_dir(tmp.join("ccting")).unwrap();
    let config = tmp.join("ccting/config.toml");
    fs::write(&config, "savings_line=false").unwrap();
    assert_eq!(savings_line_setting(xdg, home, &mut warn), Some(false));
    fs::write(&config, "bad\nbad").unwrap();
    assert_eq!(savings_line_setting(xdg, None, &mut warn), None);
    assert_eq!(warn, b"ccting: ignoring ~/.config/ccting/config.toml: line 1 does not parse\n");
}
