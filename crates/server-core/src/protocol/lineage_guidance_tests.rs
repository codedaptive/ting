// codechi:test zut
use super::lineage_guidance;
use std::path::Path;

#[test]
fn zut_guidance_names_the_depth_limit_and_both_ways_to_reduce_depth() {
    for (root, levels, expected) in [
        (
            "/work/topic",
            9,
            "/work/topic has 9 lineage levels; Ting serves a folder with at most 8. \
             Reduce the depth: set the folder's parent nearer the trunk (branch.<branch>.ccvcslibParent), \
             or rebase onto a branch nearer it; or build Ting with a higher shared::LINEAGE_LEVEL_CEILING.",
        ),
        (
            "/r",
            12,
            "/r has 12 lineage levels; Ting serves a folder with at most 8. \
             Reduce the depth: set the folder's parent nearer the trunk (branch.<branch>.ccvcslibParent), \
             or rebase onto a branch nearer it; or build Ting with a higher shared::LINEAGE_LEVEL_CEILING.",
        ),
    ] {
        assert_eq!(lineage_guidance(Path::new(root), levels), expected, "{root}");
    }
}
