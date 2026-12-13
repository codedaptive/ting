use super::*;

#[cfg(unix)]
pub(crate) fn zit_cli_orphans_gives_the_mcp_orphans_answer() {
    let _slot = process_slot(false);
    let dir = ::shared::test_support::TempDir::new("cli-orphans-same-answer");
    let root = dir.path.as_path();
    ::shared::test_repo::git(root, &["init", "-q"]);
    std::fs::write(root.join("lib.ts"), "export function original() {}\n").unwrap();
    ::shared::test_repo::git(root, &["add", "-A"]);
    ::shared::test_repo::git(root, &["commit", "-q", "-m", "base"]);
    ::shared::test_repo::git(root, &["tag", "base"]);
    std::fs::write(
        root.join("lib.ts"),
        "export function original() {}\nexport function lonelyNew() {}\n",
    ).unwrap();
    ::shared::test_repo::git(root, &["commit", "-q", "-am", "new symbol"]);
    let built = ::index_project::build_project_index(
        root,
        &::store::location::database_path(root),
        &::index_types::IndexOptions { threads: 1, ..Default::default() },
        std::time::Duration::ZERO,
        &mut |_| {},
        None,
    ).unwrap();
    assert!(built.success, "{built:?}");
    let server = settled_server(root);
    let project = IndexedProject::open(root).unwrap();
    for (format, flags) in [("text", vec![]), ("json", vec!["--json"])] {
        let args = json!({"base": "base", "format": format});
        let mcp = handle_orphans(&project, args.as_object().unwrap(), None);
        assert!(!mcp.is_error, "{mcp:?}");
        let mut cli_args = vec!["orphans", "--base", "base"];
        cli_args.extend(flags);
        let cli = run(&server, root, &cli_args);
        if format == "json" {
            let expected = masked_json(&mcp.content[0].text);
            assert_eq!(masked_json(&cli), expected);
            assert!(expected["orphans"].as_array().unwrap().iter()
                .any(|entry| entry["name"] == "lonelyNew"));
            assert!(expected["completeness"].is_object());
        } else {
            assert_eq!(masked(&cli).trim(), masked(&mcp.content[0].text).trim());
            assert!(cli.contains("lonelyNew"));
            assert_eq!(completeness_line(&cli), completeness_line(&mcp.content[0].text));
        }
    }
}
