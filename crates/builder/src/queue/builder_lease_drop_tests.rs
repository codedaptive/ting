// codechi:test rit
use super::builder_lease::BuilderLease;
use super::builder_stream::builder_stream;
use super::open_kit::open_kit;
use ::repo_state::git::temp_dir;

#[test]
fn drop_releases_the_kit_lease_and_local_key_before_returning() {
    let dir = temp_dir("builder-lease-drop");
    let path = dir.join("queue.db");
    let _kit = open_kit(&path).unwrap();
    let first = BuilderLease::take(&path).unwrap().unwrap();
    let lease_file = dir.join(format!("{}.drain.lease", builder_stream().0));
    let first_owner = std::fs::read_to_string(&lease_file).unwrap().lines().next().unwrap().to_string();
    assert!(first_owner.starts_with(&format!("pid-{}-", std::process::id())));
    drop(first);
    assert!(!lease_file.exists());
    let _second = BuilderLease::take(&path).unwrap().unwrap();
    let second_owner = std::fs::read_to_string(&lease_file).unwrap().lines().next().unwrap().to_string();
    assert_ne!(first_owner, second_owner);
}
