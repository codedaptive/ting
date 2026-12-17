// codechi:test zut
use super::ChangeStatus;

#[test]
fn names_every_status() {
    let names: Vec<&str> = [
        ChangeStatus::Added,
        ChangeStatus::Modified,
        ChangeStatus::Deleted,
        ChangeStatus::Renamed,
    ]
    .iter()
    .map(|s| s.as_str())
    .collect();
    assert_eq!(names, ["added", "modified", "deleted", "renamed"]);
}
