// codechi:test zut
use super::builder_queue_start_seed::mark_seed;
use super::pick_next::pick_next;
use super::queue_test_support::job;
use super::{JobKind, Lane, Runner};

#[test]
fn seed_at_start_releases_a_cold_slot_without_releasing_its_root() {
    let mut running = ["a", "b", "c"].map(|id| job(id, JobKind::ColdBuild, id));
    let waiting = [job("d", JobKind::ColdBuild, "d")];
    let runners = ["a", "b", "c", "d"]
        .map(|id| (id.to_owned(), Runner { repo: id.into(), lane: Lane::Base, root: id.into(), folder: None }))
        .into_iter()
        .collect::<std::collections::HashMap<_, _>>();
    let next = |active: &[_]| pick_next(&waiting, active, &runners, &runners["d"], 0, 2, |_| false);
    assert_eq!(next(&running), None);
    mark_seed(&mut running, "b").unwrap();
    assert_eq!(next(&running), Some(0));
    assert_eq!(running[1], job("b", JobKind::Seed, "b"));
}
