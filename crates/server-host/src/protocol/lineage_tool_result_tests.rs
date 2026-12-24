// codechi:test zut
use super::lineage_tool_result::lineage_tool_result;
use ::server_core::protocol::lineage_guidance;
use serde_json::json;
use std::path::Path;

#[test]
fn zut_lineage_tool_result_is_only_the_guidance() {
    for (root, levels) in [("/work/topic", 9), ("/deep/branch", 12)] {
        let text = lineage_guidance(Path::new(root), levels);
        assert_eq!(
            lineage_tool_result(Path::new(root), levels),
            json!({"message": text}),
            "{root}"
        );
    }
}
