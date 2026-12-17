// codechi:test rit
use queuekit::{wall_now_secs, DrainLease};

use super::builder_lease::BuilderLease;
use super::builder_stream::builder_stream;
use super::open_kit::open_kit;
use ::repo_state::git::temp_dir;

#[test]
fn aliases_of_a_held_queue_are_refused_even_when_the_kit_lease_is_stale() {
    let dir = temp_dir("builder-lease-alias");
    let path = dir.join("queue.db");
    let _kit = open_kit(&path).unwrap();
    let _first = BuilderLease::take(&path).unwrap().unwrap();
    DrainLease::with_ttl(&dir, &builder_stream().0, "foreign".into(), 3.0).heartbeat(wall_now_secs() - 60.0);
    assert!(BuilderLease::take(&dir.join(".").join("queue.db")).unwrap().is_none());
}

#[test]
fn a_refused_kit_lease_does_not_keep_the_local_key() {
    let dir = temp_dir("builder-lease-retry");
    let path = dir.join("queue.db");
    let _kit = open_kit(&path).unwrap();
    let foreign = DrainLease::with_ttl(&dir, &builder_stream().0, "foreign".into(), 3.0);
    assert!(foreign.try_acquire(wall_now_secs()));
    assert!(BuilderLease::take(&path).unwrap().is_none());
    foreign.release();
    let _lease = BuilderLease::take(&path).unwrap().unwrap();
}

#[test]
fn a_missing_queue_file_returns_an_error_without_registering_it() {
    let dir = temp_dir("builder-lease-missing");
    let path = dir.join("queue.db");
    assert!(BuilderLease::take(&path).is_err());
    let _kit = open_kit(&path).unwrap();
    let _lease = BuilderLease::take(&path).unwrap().unwrap();
}
