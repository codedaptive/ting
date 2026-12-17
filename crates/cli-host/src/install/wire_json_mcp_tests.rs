// codechi:test rit
mod integration {
    use super::super::{
        harness::Harness, install_manifest::InstallManifest, json_mcp_entry::NAME, mcp_wiring::McpWiring,
        wire_json_mcp::wire_json_mcp,
    };
    use shared::test_support::TempDir;

    fn stdio(command: &str) -> McpWiring {
        McpWiring::Stdio { command: command.into() }
    }

    const URL: &str = "http://127.0.0.1:4242/mcp";
    const CLAUDE_HEADERS: [(&str, &str); 3] =
        [("Ccting-Launch-Dir", "${PWD}"), ("Ccting-Tools", "${CCTING_MCP_TOOLS:-}"), ("Ccting-Session", "${CODETEAM_SESSION:-}")];
    /// `CLAUDE_HEADERS` as the pretty-printed lines of the `headers` object.
    const CLAUDE_LINES: &str = "        \"Ccting-Launch-Dir\": \"${PWD}\",\n        \"Ccting-Tools\": \"${CCTING_MCP_TOOLS:-}\",\n        \"Ccting-Session\": \"${CODETEAM_SESSION:-}\"\n";

    /// The file install writes for an HTTP entry with `headers` (already laid out as pretty-printed JSON lines).
    fn http_file(headers: &str) -> String {
        format!("{{\n  \"mcpServers\": {{\n    \"{NAME}\": {{\n      \"type\": \"http\",\n      \"url\": \"http://127.0.0.1:4242/mcp\",\n      \"headers\": {{\n{headers}      }}\n    }}\n  }}\n}}\n")
    }

    #[test]
    fn zit_http_entry_is_written_with_its_headers_and_recorded_by_url() {
        let t = TempDir::new("wire-json-http");
        let mut manifest = InstallManifest { path: t.join("state/install.json"), items: Vec::new() };
        let path = t.join("project/.mcp.json");
        let mut out = Vec::new();
        let wrote = wire_json_mcp(Harness::Claude, &path, &McpWiring::Http { url: URL.into() }, &CLAUDE_HEADERS, &mut manifest, &mut out);
        assert_eq!(wrote, Ok(true));
        assert_eq!(std::fs::read_to_string(&path).unwrap(), http_file(CLAUDE_LINES));
        let item = manifest.items.last().unwrap();
        assert_eq!((item.url.as_deref(), item.command.as_deref()), (Some(URL), None));
        assert_eq!(String::from_utf8(out).unwrap(), format!("wired {NAME} into {} over HTTP ({URL})\n", path.display()));
    }

    #[test]
    fn zit_recorded_stdio_entry_is_replaced_by_http_and_a_foreign_entry_is_skipped() {
        let t = TempDir::new("wire-json-stdio-to-http");
        let mut manifest = InstallManifest { path: t.join("state/install.json"), items: Vec::new() };
        let path = t.join("mcp.json");
        let http = McpWiring::Http { url: URL.into() };
        let mut out = Vec::new();
        assert_eq!(wire_json_mcp(Harness::Claude, &path, &stdio("/b/ccting"), &[], &mut manifest, &mut out), Ok(true));
        assert_eq!(wire_json_mcp(Harness::Claude, &path, &http, &CLAUDE_HEADERS, &mut manifest, &mut out), Ok(true));
        assert_eq!(std::fs::read_to_string(&path).unwrap(), http_file(CLAUDE_LINES));
        let foreign = t.join("foreign.json");
        let text = format!("{{\"mcpServers\":{{\"{NAME}\":{{\"command\":\"/foreign\"}}}}}}");
        std::fs::write(&foreign, &text).unwrap();
        assert_eq!(wire_json_mcp(Harness::Claude, &foreign, &http, &CLAUDE_HEADERS, &mut manifest, &mut out), Ok(false));
        assert_eq!(std::fs::read_to_string(&foreign).unwrap(), text);
        assert!(String::from_utf8(out).unwrap().contains("skipped MCP for claude"));
    }

    #[cfg(unix)]
    #[test]
    fn zit_dangling_config_link_is_an_error() {
        let t = TempDir::new("dangling-config");
        let mut manifest = InstallManifest { path: t.join("state/install.json"), items: Vec::new() };
        let path = t.join("config.json");
        let target = t.join("missing");
        std::os::unix::fs::symlink(&target, &path).unwrap();
        let mut out = Vec::new();
        assert!(wire_json_mcp(Harness::Claude, &path, &stdio("/b/ours"), &[], &mut manifest, &mut out).is_err());
        assert_eq!(std::fs::read_link(&path).unwrap(), target);
        assert!(!target.exists());
    }

    #[test]
    fn zit_records_whether_servers_key_existed() {
        let t = TempDir::new("servers-origin");
        for (name, before, expected) in [("missing", "{}", true), ("empty", r#"{"mcpServers":{}}"#, false)] {
            let path = t.join(name);
            std::fs::write(&path, before).unwrap();
            let mut manifest = InstallManifest { path: t.join(&format!("{name}-manifest")), items: Vec::new() };
            wire_json_mcp(Harness::Claude, &path, &stdio("/b/ours"), &[], &mut manifest, &mut Vec::new()).unwrap();
            assert_eq!(manifest.items.last().unwrap().created_servers, expected);
        }
    }

    #[test]
    fn zit_writes_pretty_json_records_creation_and_refuses_non_objects() {
        let t = TempDir::new("wire-json");
        let mut manifest = InstallManifest { path: t.join("state/install.json"), items: Vec::new() };
        let path = t.join("home/.cursor/mcp.json");
        let mut out = Vec::new();
        wire_json_mcp(Harness::Cursor, &path, &stdio("/b/ours"), &[], &mut manifest, &mut out).unwrap();
        let expected = "{\n  \"mcpServers\": {\n    \"ccting\": {\n      \"command\": \"/b/ours\",\n      \"args\": [\n        \"serve\",\n        \"--mcp\"\n      ]\n    }\n  }\n}\n";
        assert_eq!(std::fs::read_to_string(&path).unwrap(), expected);
        let mcp = manifest.items.last().unwrap();
        assert_eq!((mcp.created_file, mcp.command.as_deref(), mcp.harness), (true, Some("/b/ours"), Some(Harness::Cursor)));
        let bad = t.join("home/.claude.json");
        for text in ["[1]", "{\"mcpServers\": 3}", "not json"] {
            std::fs::write(&bad, text).unwrap();
            assert!(wire_json_mcp(Harness::Claude, &bad, &stdio("/b/ours"), &[], &mut manifest, &mut out).is_err());
            assert_eq!(std::fs::read_to_string(&bad).unwrap(), text);
        }
    }
}
