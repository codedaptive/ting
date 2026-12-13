use cli_host_harness::fake_install_system::FakeInstallSystem;
use cli_host_harness::{Harness, InstallLocation};
use cli_host_json::NAME;
use crate::test_support::{read, Fixture};
use cli_host_toml::ENTRY_PATH;
use ::server_host::daemon::default_state_dir;
use serde_json::{json, Value};
use shared::PROGRAM_NAME;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

fn bin(name: &str) -> String { format!(".local/bin/{name}") }

#[cfg(unix)]
#[test]
fn zit_places_executable_without_links_and_manifest() {
    let f = Fixture::new();
    assert_eq!(f.install(&["-y"], "").0, 0);
    let binary = f.home(&bin(PROGRAM_NAME));
    assert_eq!(std::fs::read(&binary).unwrap(), b"ccting executable bytes");
    assert_ne!(std::fs::metadata(&binary).unwrap().permissions().mode() & 0o111, 0);
    let placed: Vec<_> = std::fs::read_dir(f.home(".local/bin")).unwrap().map(|entry| entry.unwrap().file_name()).collect();
    assert_eq!(placed, [PROGRAM_NAME], "one name, no link");
    let manifest: Value = serde_json::from_str(&read(f.home(".local/state/ccting/install.json"))).unwrap();
    let items = manifest["items"].as_array().unwrap();
    assert!(items.iter().any(|item| item["kind"] == "binary" && item["path"] == binary.to_str().unwrap()), "no binary item: {manifest}");
    assert!(!items.iter().any(|item| item["kind"] == "link"), "a link item: {manifest}");
}

#[cfg(unix)]
#[test]
fn zit_install_retires_a_recorded_link_and_leaves_a_changed_one() {
    let f = Fixture::new();
    let (binary, link, changed) = (f.home(&bin(PROGRAM_NAME)), f.home(&bin("retired")), f.home(&bin("changed")));
    f.dir(".local/bin");
    std::os::unix::fs::symlink(&binary, &link).unwrap();
    std::os::unix::fs::symlink(f.home("elsewhere"), &changed).unwrap();
    let items = [&link, &changed].map(|path| json!({"kind": "link", "path": path, "target": binary}));
    f.write(".local/state/ccting/install.json", &json!({"items": items}).to_string());
    assert_eq!(f.install(&["-y"], "").0, 0);
    assert!(std::fs::symlink_metadata(&link).is_err(), "the recorded link is still there");
    assert_eq!(std::fs::read_link(&changed).unwrap(), f.home("elsewhere"));
    let manifest: Value = serde_json::from_str(&read(f.home(".local/state/ccting/install.json"))).unwrap();
    let links: Vec<&Value> = manifest["items"].as_array().unwrap().iter().filter(|item| item["kind"] == "link").map(|item| &item["path"]).collect();
    assert_eq!(links, [changed.to_str().unwrap()], "{manifest}");
}

#[cfg(unix)]
#[test]
fn zit_dangling_json_config_reports_error() {
    let f = Fixture::new();
    f.dir(".claude");
    let path = f.home(".claude.json");
    let target = f.home("missing-config");
    std::os::unix::fs::symlink(&target, &path).unwrap();
    let (code, _, err) = f.install(&["-y", "--target", "claude", "--mode", "mcp"], "");
    assert_eq!(code, 1, "{err}");
    assert!(!err.is_empty());
    assert_eq!(std::fs::read_link(&path).unwrap(), target);
    assert!(!target.exists());
}

#[test]
fn zit_no_place_and_package_prefixes_skip_binary_copy() {
    for (prefix, args, message) in [(None, vec!["-y", "--no-place"], "skip"), (Some("/opt/homebrew"), vec!["-y"], "/opt/homebrew"), (Some("/usr/local"), vec!["-y"], "/usr/local"), (Some("/home/linuxbrew/.linuxbrew"), vec!["-y"], "/home/linuxbrew/.linuxbrew")] {
        let mut f = Fixture::new();
        if let Some(prefix) = prefix { f.env.current_exe = format!("{prefix}/bin/{PROGRAM_NAME}").into(); }
        let (code, out, _) = f.install(&args, "");
        assert_eq!(code, 0);
        assert!(out.to_lowercase().contains(message));
        assert!(!f.home(".local/bin").exists());
    }
}

#[test]
fn zit_existing_unowned_binary_is_preserved() {
    let f = Fixture::new();
    f.write(&bin(PROGRAM_NAME), "foreign binary");
    let (code, out, _) = f.install(&["-y"], "");
    assert_eq!(code, 0);
    assert_eq!(read(f.home(&bin(PROGRAM_NAME))), "foreign binary");
    assert!(out.to_lowercase().contains("skip"));
}

#[test]
fn zit_path_note_only_when_bin_is_not_on_path() {
    for on_path in [false, true] {
        let mut f = Fixture::new();
        if on_path { f.env.path = Some(f.home(".local/bin").display().to_string()); }
        let (code, out, _) = f.install(&["-y"], "");
        assert_eq!(code, 0);
        let note = out.lines().any(|line| line.contains("PATH") && line.contains(&f.home(".local/bin").display().to_string()));
        assert_eq!(note, !on_path);
    }
}

#[path = "harness_selection.rs"]
mod harness_selection;
#[path = "install_service.rs"]
mod install_service;

#[test]
fn malformed_mcp_config_does_not_prevent_installing_the_skill() {
    let f = Fixture::new();
    f.dir(".claude");
    f.write(".claude.json", "[]");
    let (code, _, err) = f.install(&["-y", "--target", "claude", "--mode", "both"], "");
    assert_eq!(code, 1);
    assert!(!err.is_empty());
    assert_eq!(read(f.home(".claude.json")), "[]");
    assert!(f.home(".claude/skills/ccting/SKILL.md").is_file());
}
