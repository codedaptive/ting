// codechi:test zut
use serde_json::json;

use super::read_only_annotations::read_only_annotations;

#[test]
fn are_the_forks_four_hints_in_its_order() {
    let annotations = read_only_annotations();
    assert_eq!(
        annotations.to_string(),
        json!({"readOnlyHint": true, "destructiveHint": false, "idempotentHint": true, "openWorldHint": false})
            .to_string()
    );
}
