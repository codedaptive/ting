use super::engine_ensure_start_tests::Probe;
use super::engine_registered_overlay_open_tests::overlay;
use ::shared::test_repo::TempDir;

#[test]
fn gone_layer_base_names_the_missing_layer_or_folder_in_the_stack() {
    let tmp = TempDir::new("gone-layer-base");
    let anchor = tmp.path.canonicalize().unwrap();
    let state = anchor.join("state");
    let base = anchor.join("base");
    let mid = anchor.join("mid");
    let top = anchor.join("top");
    let present = anchor.join("present");
    let plain = anchor.join("plain");
    let lost = anchor.join("lost");
    for root in [&top, &present] {
        std::fs::create_dir(root).unwrap();
    }
    overlay(&state, &present, &plain, None, None);
    overlay(&state, &top, &mid, None, None);
    overlay(&state, &mid, &base, None, None);
    overlay(&state, &lost, &present, None, None);
    std::fs::remove_dir(&base).unwrap();
    let probe = Probe::new(Some(state));
    for (root, expected) in [
        (&present, None),
        (&top, Some(format!("{} is gone", base.display()))),
        (&lost, Some(format!("{} is gone", lost.display()))),
    ] {
        assert_eq!(probe.engine.gone_layer_base(root), expected, "{}", root.display());
    }
    let stateless = Probe::new(None);
    assert_eq!(stateless.engine.gone_layer_base(&lost), Some(format!("{} is gone", lost.display())));
    assert_eq!(stateless.engine.gone_layer_base(&present), None);
}
