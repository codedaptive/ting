use crate::test_support::{read, Fixture};
use serde_json::{json, Value};

#[test]
fn uninstall_retries_only_the_recorded_user_entry() {
    let mut f = Fixture::new();
    let executable = f.home(&format!("grok{}", std::env::consts::EXE_SUFFIX));
    std::fs::copy(std::env::current_exe().unwrap(), executable).unwrap();
    f.env.path = Some(f.env.home.display().to_string());
    f.write(".grok/config.toml", "keep = true");
    f.dir(".cursor");
    assert_eq!(f.install(&["-y"], "").0, 0);
    assert_eq!(f.system.lines(), [
        "grok mcp list".to_owned(),
        format!("grok mcp add ccting -- {} serve --mcp", f.home(".local/bin/ccting").display()),
    ]);
    assert!(f.home(".grok/skills/ccting/SKILL.md").exists());
    assert_eq!(std::fs::read_dir(f.home(".cursor")).unwrap().count(), 0);
    let remove = "grok mcp remove ccting";
    f.system.fails.push(remove.into());
    f.env.system = Box::new(f.system.clone());
    assert_eq!(f.uninstall(&[]).0, 1);
    let record: Value = serde_json::from_str(&read(f.state("install.json"))).unwrap();
    let items = record["items"].as_array().unwrap();
    assert!(items.iter().any(|item| item["name"] == "ccting" && item["scope"] == "user"));
    assert!(!f.home(".grok/skills/ccting/SKILL.md").exists());
    f.system.fails.clear();
    f.env.system = Box::new(f.system.clone());
    assert_eq!(f.uninstall(&[]).0, 0);
    assert_eq!(&f.system.lines()[2..], [remove, remove]);
    assert!(!f.state("install.json").exists());
    assert_eq!(read(f.home(".grok/config.toml")), "keep = true");
}

#[test]
fn retired_cursor_records_still_uninstall() {
    let f = Fixture::new();
    let config = ".cursor/mcp.json";
    let skill = ".cursor/skills/ccting/SKILL.md";
    f.write(config, r#"{"mcpServers":{"ccting":{"command":"/ours","args":["serve","--mcp"]},"other":{}}}"#);
    f.write(skill, "a");
    f.write(".local/state/ccting/install.json", &json!({"items":[
        {"kind":"mcp","harness":"cursor","path":f.home(config),"command":"/ours"},
        {"kind":"skill","harness":"cursor","path":f.home(skill),"digest":"fnv1a64:af63dc4c8601ec8c"}
    ]}).to_string());
    assert_eq!(f.install(&["-y", "--no-place"], "").0, 0);
    assert_eq!(read(f.home(skill)), "a");
    assert_eq!(f.uninstall(&[]).0, 0);
    assert_eq!(serde_json::from_str::<Value>(&read(f.home(config))).unwrap(), json!({"mcpServers":{"other":{}}}));
    assert!(!f.home(skill).exists());
    assert!(f.system.lines().is_empty());
}
