// codechi:test zut
use super::GlobStep;

#[test]
fn cargo_glob_continuation_clones_keep_capture_boundaries() {
    let step = GlobStep::Save(3, 2);
    assert!(matches!(step.clone(), GlobStep::Save(3, 2)));
}
