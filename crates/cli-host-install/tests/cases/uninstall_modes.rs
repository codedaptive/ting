use super::*;

#[test]
fn zit_no_manifest_does_not_touch_foreign_files() {
    let f = Fixture::new(); f.write(&bin(PROGRAM_NAME), "foreign");
    let (code, out, _) = f.uninstall(&["-y"]);
    assert_eq!(code, 0); assert!(out.to_lowercase().contains("nothing"));
    assert_eq!(read(f.home(&bin(PROGRAM_NAME))), "foreign");
}

#[cfg(unix)]
#[test]
fn zit_uninstall_on_a_terminal_asks_nothing_and_removes() {
    let mut f = Fixture::new();
    f.dir(".claude");
    assert_eq!(f.install(&["-y"], "").0, 0);
    assert!(f.home(&bin(PROGRAM_NAME)).exists());
    assert!(f.home(".local/state/ccting/install.json").exists());
    record_link(&f, "recorded-link");
    f.env.interactive = true;
    let (code, out, err) = f.uninstall(&[]);
    assert_eq!(code, 0, "{err}");
    assert!(!out.contains("[y/N]"), "{out}");
    assert!(!out.contains("Nothing removed"), "{out}");
    for path in [bin(PROGRAM_NAME).as_str(), bin("recorded-link").as_str(), ".claude/skills/ccting/SKILL.md", ".local/state/ccting/install.json"] {
        assert!(std::fs::symlink_metadata(f.home(path)).is_err(), "still present: {path}");
    }
}

#[test]
fn zit_uninstall_yes_flags_have_the_same_result_as_no_flag() {
    let mut results = Vec::new();
    for args in [&[][..], &["-y"][..], &["--yes"][..]] {
        let mut f = Fixture::new();
        f.dir(".claude");
        assert_eq!(f.install(&["-y"], "").0, 0);
        f.env.interactive = true;
        let (code, out, err) = f.uninstall(args);
        assert_eq!(code, 0, "{err}");
        assert!(!f.home(&bin(PROGRAM_NAME)).exists());
        assert!(!f.home(".local/state/ccting/install.json").exists());
        let home = f.env.home.to_string_lossy();
        results.push((out.replace(home.as_ref(), "<home>"), err.replace(home.as_ref(), "<home>")));
    }
    assert_eq!(results[0], results[1]);
    assert_eq!(results[0], results[2]);
}

#[test]
fn install_zit_uninstall_removes_service_before_entries() {
    for (os, service) in [
        ("linux", ".config/systemd/user/ccting.service"),
        ("macos", "Library/LaunchAgents/com.codedaptive.ccting.plist"),
    ] {
        let mut f = Fixture::new(); f.env.os = os; f.dir(".claude");
        assert_eq!(f.install(&["-y", "--mode", "mcp"], "").0, 0, "{os}");
        assert!(f.home(service).exists(), "{os}: service not installed");
        f.system.calls.borrow_mut().clear();
        let (code, out, err) = f.uninstall(&["-y"]);
        assert_eq!(code, 0, "{os}: {err}");
        let expected: Vec<String> = if os == "linux" {
            vec!["systemctl --user disable --now ccting.service".into(), "systemctl --user daemon-reload".into()]
        } else {
            vec!["id -u".into(), "launchctl bootout gui/501/com.codedaptive.ccting".into()]
        };
        assert_eq!(f.system.lines(), expected, "{os}");
        assert!(!f.home(service).exists(), "{os}");
        assert!(!f.home(".claude.json").exists(), "{os}");
        assert!(!f.state("install.json").exists(), "{os}");
        let service_line = out.lines().position(|line| line.contains(&f.home(service).display().to_string())).unwrap();
        let config_line = out.lines().position(|line| line.contains(&f.home(".claude.json").display().to_string())).unwrap();
        assert!(service_line < config_line, "{os}: {out}");
    }
}

#[test]
fn install_zit_uninstall_preserves_changed_service_without_calls() {
    let f = Fixture::new(); f.dir(".claude");
    assert_eq!(f.install(&["-y", "--mode", "mcp"], "").0, 0);
    let service = ".config/systemd/user/ccting.service";
    assert!(f.home(service).exists(), "service not installed");
    f.write(service, "user changed service");
    f.system.calls.borrow_mut().clear();
    let (code, _, err) = f.uninstall(&["-y"]);
    assert_eq!(code, 0, "{err}");
    assert_eq!(read(f.home(service)), "user changed service");
    assert!(f.system.lines().is_empty());
}
