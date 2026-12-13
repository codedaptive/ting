use super::*;

/// Prime a different root for init. Index must start with the target initialized.
pub(crate) fn interactive_reindex() {
    crate::cases::table(&[("init", ()), ("index", ())], |command, _| reindex(command));
}

fn reindex(command: &str) {
    let _slot = process_slot(false);
    let other = (command == "init").then(|| fixture(true));
    let (_dir, root) = fixture(false);
    let server = Server::outside_root();
    init(&server, other.as_ref().map_or(&root, |(_, path)| path));
    let env = ::cli_support_server::ServeEnv {
        state_dir: Some(server.state.to_string_lossy().into_owned()),
        no_watchdog: Some("1".into()),
        ppid_poll: Some("0".into()),
        ..Default::default()
    };
    let mut out = Vec::new();
    let mut err = Vec::new();
    let status = ::cli_index_maintenance::index_maintenance_command(
        command,
        &[root.to_string_lossy().into_owned()],
        &root,
        &env,
        &::cli_support_terminal::ASCII_GLYPHS,
        true,
        &mut Cursor::new("y\n"),
        &mut out,
        &mut err,
    );
    assert_eq!(status, 0, "{command}: {}", String::from_utf8_lossy(&err));
    let stdout = String::from_utf8(out).unwrap();
    for text in [
        format!("Index it now? Adds it to {PROJECT_CONFIG_FILENAME}."),
        format!("Added 1 entry to {PROJECT_CONFIG_FILENAME} {} re-indexing…", ::cli_support_terminal::ASCII_GLYPHS.dash),
        "Indexed 1 files".to_string(),
    ] {
        assert!(stdout.contains(&text), "missing {text:?} in {stdout:?}");
    }
    if command == "index" {
        assert!(stdout.contains("Done"), "{stdout}");
    }
    let config: serde_json::Value = serde_json::from_slice(&std::fs::read(root.join(PROJECT_CONFIG_FILENAME)).unwrap()).unwrap();
    assert_eq!(config["includeIgnored"], serde_json::json!(["/child/"]));
}
