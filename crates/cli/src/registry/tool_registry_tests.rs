// codechi:test rit
use super::tool_registry::tool_registry;

#[test]
fn zut_every_registered_tool_is_listed_in_fork_order_with_project_path_required() {
    let registry = tool_registry();
    let definitions = registry.definitions();
    // `definitions` lists each tool under its registered, bare name.
    let names: Vec<&str> = definitions.iter().map(|d| d["name"].as_str().unwrap()).collect();
    assert_eq!(
        names,
        [
            "search",
            "callers",
            "callees",
            "impact",
            "node",
            "explore",
            "status",
            "files",
            "grep",
            "blast",
            "orphans",
            "suspects",
            "symbol",
            "symbols_in",
            "changed",
            "parse_check",
            "references",
            "reachable",
            "orphaned_by",
            "module_path",
            "imports",
            "inline_check"
        ]
    );
    for definition in &definitions {
        let required = definition["inputSchema"]["required"].as_array().unwrap();
        assert!(
            required.contains(&serde_json::json!("projectPath")),
            "{definition}"
        );
    }
    assert!(registry.get("grep").is_some());
    assert!(registry.get("blast").is_some());
    assert!(registry.get("orphans").is_some());
    assert!(registry.get("suspects").is_some());
    assert!(registry.get("files").is_some());
    assert!(registry.get("explore").is_some());
    assert!(registry.get("references").is_some());
    assert!(registry.get("reachable").is_some());
    assert!(registry.get("orphaned_by").is_some());
    assert!(registry.get("module_path").is_some());
    assert!(registry.get("imports").is_some());
    assert!(registry.get("inline_check").is_some());
}

mod integration {
    use super::super::tool_registry::tool_registry;

    #[test]
    fn zit_prompt_hook_is_a_cli_command_that_picks_its_own_index() {
        let registry = tool_registry();
        let command = registry.cli_command("prompt-hook").expect("prompt-hook is registered");
        assert!(command.picks_its_own_index());
    }
}

#[test]
fn zut_only_status_observes_without_asking() {
    let registry = tool_registry();
    for (name, expected) in [
        ("status", false),
        ("explore", true),
        ("search", true),
        ("grep", true),
        ("callers", true),
    ] {
        let tool = registry.get(name).unwrap();
        assert_eq!(tool.asks_for_queued_job(), expected, "{name}");
    }
}
