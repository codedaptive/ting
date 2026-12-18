// codechi:test zit
use super::cli_root::CliRoot;
use crate::engine::engine_ensure_start_tests::Probe;
use crate::engine::engine_registered_overlay_open_tests::overlay;
use ::shared::test_repo::TempDir;

#[test]
fn zut_pick_returns_building_while_the_registered_overlay_ensure_blocks() {
    let tmp = TempDir::new("cli-root-overlay");
    let root = tmp.path.canonicalize().unwrap();
    let state = root.join("state");
    let folder = Some(".named");
    overlay(&state, &root, &root.join("base"), folder, None);
    let probe = Probe::new(Some(state));
    let start = root.clone();
    let picked = probe.prompt(move |engine| CliRoot::pick(engine, &start, false, folder));
    assert!(matches!(picked, CliRoot::Building(path) if path == root));
    probe.expect(&root, &root, folder);
}
