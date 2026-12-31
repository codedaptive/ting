// codechi:test rit
mod integration {
    use super::super::{
        harness::Harness, install_manifest::InstallManifest, mcp_wiring::McpWiring, toml_mcp_entry::ENTRY_PATH,
        wire_toml_mcp::wire_toml_mcp,
    };
    use shared::test_support::TempDir;

    fn stdio(command: &str) -> McpWiring {
        McpWiring::Stdio { command: command.into() }
    }

    const URL: &str = "http://127.0.0.1:4242/mcp";
    const CODEX_HEADERS: [(&str, &str); 3] =
        [("Ccting-Launch-Dir", "PWD"), ("Ccting-Tools", "CCTING_MCP_TOOLS"), ("Ccting-Session", "CODETEAM_SESSION")];

    #[test]
    fn zit_recorded_stdio_entry_is_replaced_by_the_http_block_and_a_foreign_one_is_skipped() {
        let t = TempDir::new("wire-toml-http");
        let mut manifest = InstallManifest { path: t.join("state/install.json"), items: Vec::new() };
        let path = t.join("config.toml");
        std::fs::write(&path, "model = \"o3\"\n").unwrap();
        let http = McpWiring::Http { url: URL.into() };
        let mut out = Vec::new();
        assert_eq!(wire_toml_mcp(Harness::Codex, &path, &stdio("/b/ccting"), &[], &mut manifest, &mut out), Ok(true));
        assert_eq!(wire_toml_mcp(Harness::Codex, &path, &http, &CODEX_HEADERS, &mut manifest, &mut out), Ok(true));
        let [table, name] = ENTRY_PATH;
        let block = format!("[{table}.{name}]\nurl = \"http://127.0.0.1:4242/mcp\"\nenv_http_headers = {{ \"Ccting-Launch-Dir\" = \"PWD\", \"Ccting-Tools\" = \"CCTING_MCP_TOOLS\", \"Ccting-Session\" = \"CODETEAM_SESSION\" }}\n");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), format!("model = \"o3\"\n\n{block}"));
        assert_eq!((manifest.items[0].url.as_deref(), manifest.items[0].command.as_deref()), (Some(URL), None));
        assert!(String::from_utf8(out).unwrap().ends_with(&format!("wired {name} into {} over HTTP ({URL})\n", path.display())));
        let foreign = t.join("foreign.toml");
        std::fs::write(&foreign, &block).unwrap();
        let mut out = Vec::new();
        assert_eq!(wire_toml_mcp(Harness::Codex, &foreign, &http, &CODEX_HEADERS, &mut manifest, &mut out), Ok(false));
        assert_eq!(std::fs::read_to_string(&foreign).unwrap(), block);
        assert!(String::from_utf8(out).unwrap().contains("skipped MCP for codex"));
    }

    #[test]
    fn zit_appends_the_block_replaces_its_own_and_leaves_a_foreign_one() {
        let t = TempDir::new("wire-toml");
        let mut manifest = InstallManifest { path: t.join("state/install.json"), items: Vec::new() };
        let path = t.join("home/.codex/config.toml");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, "model = \"o3\"\n").unwrap();
        let mut out = Vec::new();
        wire_toml_mcp(Harness::Codex, &path, &stdio("/old"), &[], &mut manifest, &mut out).unwrap();
        wire_toml_mcp(Harness::Codex, &path, &stdio("/new"), &[], &mut manifest, &mut out).unwrap();
        let block = "[mcp_servers.ccting]\ncommand = \"/new\"\nargs = [\"serve\", \"--mcp\"]\n";
        assert_eq!(std::fs::read_to_string(&path).unwrap(), format!("model = \"o3\"\n\n{block}"));
        assert_eq!((manifest.items[0].command.as_deref(), manifest.items[0].created_file), (Some("/new"), false));
        let foreign = t.join("other/config.toml");
        std::fs::create_dir_all(foreign.parent().unwrap()).unwrap();
        std::fs::write(&foreign, block).unwrap();
        wire_toml_mcp(Harness::Codex, &foreign, &stdio("/b/ours"), &[], &mut manifest, &mut out).unwrap();
        assert_eq!(std::fs::read_to_string(&foreign).unwrap(), block);
        assert!(String::from_utf8(out).unwrap().contains("skipped MCP for codex"));
    }

    #[test]
    fn zit_reinstall_replaces_a_recorded_entry_whose_args_span_lines() {
        let t = TempDir::new("wire-toml-multiline");
        let mut manifest = InstallManifest { path: t.join("state/install.json"), items: Vec::new() };
        let path = t.join("config.toml");
        std::fs::write(&path, "model = \"o3\"\n").unwrap();
        let mut out = Vec::new();
        wire_toml_mcp(Harness::Codex, &path, &stdio("/old"), &[], &mut manifest, &mut out).unwrap();
        let edited = "model = \"o3\"\n\n[mcp_servers.ccting]\ncommand = \"/old\"\nargs = [\n  [\"x\"],\n]\n[after]\nx = 1\n";
        std::fs::write(&path, edited).unwrap();
        wire_toml_mcp(Harness::Codex, &path, &stdio("/new"), &[], &mut manifest, &mut out).unwrap();
        assert_eq!(
            std::fs::read_to_string(&path).unwrap(),
            "model = \"o3\"\n[after]\nx = 1\n\n[mcp_servers.ccting]\ncommand = \"/new\"\nargs = [\"serve\", \"--mcp\"]\n"
        );
    }

    #[cfg(unix)]
    #[test]
    fn zit_dangling_config_symlink_is_not_written_through() {
        let t = TempDir::new("wire-toml-dangling");
        let path = t.join("config.toml");
        let target = t.join("missing.toml");
        std::os::unix::fs::symlink(&target, &path).unwrap();
        let mut manifest = InstallManifest { path: t.join("state/install.json"), items: Vec::new() };
        let result = wire_toml_mcp(Harness::Codex, &path, &stdio("/ours"), &[], &mut manifest, &mut Vec::new());
        assert!(result.is_err(), "dangling config must not be written through");
        assert_eq!(std::fs::read_link(&path).unwrap(), target);
        assert!(!target.exists());
    }

    macro_rules! foreign_entry {
        ($name:ident, $text:expr) => {
            #[test]
            fn $name() {
                let t = TempDir::new("wire-toml-foreign");
                let path = t.join("config.toml");
                std::fs::write(&path, $text).unwrap();
                let mut manifest = InstallManifest { path: t.join("state/install.json"), items: Vec::new() };
                let mut out = Vec::new();
                wire_toml_mcp(Harness::Codex, &path, &stdio("/ours"), &[], &mut manifest, &mut out).unwrap();
                assert_eq!(std::fs::read_to_string(&path).unwrap(), $text);
                assert!(String::from_utf8(out).unwrap().contains("skipped MCP for codex"));
            }
        };
    }
    foreign_entry!(zit_foreign_comment_header, "[mcp_servers.ccting] # mine\ncommand = \"foreign\"\n");
    foreign_entry!(zit_foreign_quoted_header, "[ mcp_servers . \"ccting\" ]\ncommand = \"foreign\"\n");
    foreign_entry!(zit_foreign_quoted_keys, "[\"mcp_servers\".'ccting']\ncommand = \"foreign\"\n");
    foreign_entry!(zit_foreign_subtable, "[mcp_servers.ccting.env]\nKEY = \"foreign\"\n");
    foreign_entry!(zit_foreign_root_dotted_key, "mcp_servers.ccting.command = \"foreign\"\n");
    foreign_entry!(zit_foreign_table_inline_entry, "[mcp_servers]\nccting = { command = \"foreign\" }\n");
    foreign_entry!(zit_foreign_table_dotted_key, "[mcp_servers]\nccting.command = \"foreign\"\n");
    foreign_entry!(zit_foreign_root_inline_table, "mcp_servers = { other = {} }\n");
}
