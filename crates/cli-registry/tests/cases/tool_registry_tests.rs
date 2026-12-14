use cli_registry::tool_registry;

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
            "inline_check",
            "refactor_candidates"
        ]
    );
    for definition in &definitions {
        tool_protocol::contracts::tool(registry.get(definition["name"].as_str().unwrap()).unwrap());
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
    use cli_registry::tool_registry;

    #[test]
    fn zit_prompt_hook_is_a_cli_command_that_picks_its_own_index() {
        let registry = tool_registry();
        let command = registry.cli_command("prompt-hook").expect("prompt-hook is registered");
        for name in registry.cli_command_names() {
            tool_protocol::contracts::cli_command(registry.cli_command(name).unwrap(),
                &serde_json::from_value(serde_json::json!({
                    "command": name, "args": [], "start": "/repo", "launchDir": "/repo"
                })).unwrap(), name == "prompt-hook", None);
        }
        assert!(command.picks_its_own_index());
    }
}
