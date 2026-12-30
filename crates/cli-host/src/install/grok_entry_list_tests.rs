// codechi:test zut
use super::{
    fake_install_system::FakeInstallSystem, grok_entry::GrokEntry, item_kind::ItemKind,
    manifest_item::ManifestItem,
};
use std::path::Path;

#[test]
fn zut_only_a_recorded_stdio_server_can_be_ours() {
    let item = ManifestItem {
        command: Some("/ours".into()),
        ..ManifestItem::new(ItemKind::Mcp, Path::new("/home/.grok/config.toml"))
    };
    let remote = ManifestItem { command: None, url: Some("https://ours".into()), ..item.clone() };
    let recorded = Some(&item);
    let listed = r#"[{"name":"ccting","command":"/ours"}]"#;
    for (case, stdout, record, expected) in [
        ("gone", "[]", recorded, Some(GrokEntry::Gone)),
        ("unrecorded", listed, None, Some(GrokEntry::Foreign)),
        ("unrecorded name only", r#"[{"name":"ccting"}]"#, None, Some(GrokEntry::Unknown)),
        ("unrecorded null", r#"[{"name":"ccting","command":null}]"#, None, Some(GrokEntry::Unknown)),
        ("same", listed, recorded, Some(GrokEntry::Ours)),
        ("changed", r#"[{"name":"ccting","command":"/other"}]"#, recorded, Some(GrokEntry::Foreign)),
        ("url", r#"[{"name":"ccting","url":"https://example.org"}]"#, recorded, Some(GrokEntry::Foreign)),
        ("both", r#"[{"name":"ccting","url":null,"command":"/ours"}]"#, recorded, Some(GrokEntry::Ours)),
        ("args", r#"[{"name":"ccting","args":["run",{"bin":"/ours"}]}]"#, recorded, Some(GrokEntry::Ours)),
        ("remote", r#"[{"name":"ccting","server":{"uri":"https://ours"}}]"#, Some(&remote), Some(GrokEntry::Ours)),
        ("prefix", r#"[{"name":"ccting","args":["/ours2"]}]"#, recorded, Some(GrokEntry::Foreign)),
        ("invalid command", r#"[{"name":"ccting","command":null}]"#, recorded, Some(GrokEntry::Unknown)),
        ("name only", r#"[{"name":"ccting"}]"#, recorded, Some(GrokEntry::Unknown)),
        ("invalid", "not json", recorded, None),
        ("failed", "[]", recorded, None),
    ] {
        let mut system = FakeInstallSystem::new();
        system.outputs.push(("grok mcp list --json".into(), stdout.into()));
        if case == "failed" { system.fails.push("grok mcp list --json".into()); }
        assert!(GrokEntry::list(&system, "grok", record).ok() == expected, "{case}");
    }
}
