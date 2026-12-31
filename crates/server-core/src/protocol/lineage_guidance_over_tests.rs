// codechi:test zut
use super::lineage_guidance_over::guidance_with;
use std::path::Path;

#[test]
fn zut_lineage_guidance_over() {
    let root = Path::new("/work/topic");
    assert_eq!(guidance_with(root, |_| None), None);
    let guidance = guidance_with(root, |path| (path == root).then_some(10)).unwrap();
    assert!(guidance.contains("/work/topic has 10 lineage levels"));
    assert!(guidance.contains("LINEAGE_LEVEL_CEILING"));
}
