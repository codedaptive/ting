// codechi:test zut
use super::written_path::written_path;

#[test]
fn up_to_the_last_segment_equal_to_the_name() {
    assert_eq!(
        written_path("API.PackageController.Model", "Model").as_deref(),
        Some("API::PackageController::Model")
    );
    assert_eq!(
        written_path("A.Model.Model.x", "Model").as_deref(),
        Some("A::Model::Model")
    );
    assert_eq!(written_path("A.B", "C"), None);
}
