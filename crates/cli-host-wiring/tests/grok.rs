use cli_host_harness::parse_install_args;
use cli_host_manifest::InstallManifest;
use cli_host_wiring::wire_harnesses;
use cli_install_fake::{test_env, FakeInstallSystem};
use shared::test_support::TempDir;

#[test]
fn list_before_add_protects_foreign_entries_and_records_only_success() {
    for case in ["foreign", "owned", "list error", "add error"] {
        let tmp = TempDir::new("grok-wiring");
        let mut env = test_env(tmp.join("home"), tmp.join("project"), tmp.join("my bin/ccting"));
        let exe = tmp.join(&format!("grok{}", std::env::consts::EXE_SUFFIX));
        std::fs::copy(std::env::current_exe().unwrap(), &exe).unwrap();
        env.path = Some(exe.parent().unwrap().display().to_string());
        let mut fake = FakeInstallSystem::new();
        let list = "grok mcp list".to_string();
        let add = format!("grok mcp add ccting -- {} serve --mcp", env.current_exe.display());
        match case {
            "list error" => fake.fails.push(list.clone()),
            "add error" => fake.fails.push(add.clone()),
            _ => {}
        }
        env.system = Box::new(fake.clone());
        let mut manifest = InstallManifest { path: tmp.join("install.json"), items: vec![] };
        let opts = parse_install_args(&["-y".into(), "--mode=mcp".into()]).unwrap();
        let run = |manifest: &mut InstallManifest, out: &mut Vec<u8>| {
            wire_harnesses(&opts, &env, &env.current_exe, manifest, &mut &b""[..], out)
        };
        let mut out = Vec::new();
        if case == "foreign" {
            env.system.run("grok", &["mcp", "add", "ccting", "--", "/other"]).unwrap();
        } else if case == "owned" {
            env.system.run("grok", &["mcp", "add", "ccting-dev", "--", "ccting"]).unwrap();
            assert!(run(&mut manifest, &mut out).is_empty());
            assert!(manifest.items[0].is_grok_mcp());
        }
        fake.calls.borrow_mut().clear();
        let errors = run(&mut manifest, &mut out);
        assert_eq!(errors, if case.ends_with("error") { vec!["failed"] } else { vec![] });
        let expected = if matches!(case, "foreign" | "list error") { vec![list] } else { vec![list, add] };
        assert_eq!(fake.lines(), expected, "{case}");
        assert_eq!(manifest.items.len(), usize::from(case == "owned"));
        if case == "foreign" {
            assert!(String::from_utf8(out).unwrap().contains("skipped"));
        }
        assert!(!env.home.join(".grok/config.toml").exists());
    }
}
