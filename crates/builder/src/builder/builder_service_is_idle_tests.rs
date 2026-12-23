// codechi:test zit
use super::builder_test_support::{default_key, idle_shared, repo};
use super::hold_phase::HoldPhase;
use super::hold::Hold;
use super::BuilderService;
use crate::{JobKind, Lane, Runner};

#[test]
fn only_live_runners_and_jobs_prevent_idle_exit() {
    let (shared, _recorded) = idle_shared("service-idle");
    let service = BuilderService {
        shared,
        threads: Default::default(),
        teardown: Default::default(),
        teardown_joined: Default::default(),
    };
    service.shared.lock().holds.insert(default_key("/held"), Hold::opening(1));
    assert!(service.is_idle());
    let root = repo("service-idle-open");
    let key = default_key(root.to_str().unwrap());
    let store = ::store::Store::open_writer(&::store::location::database_path(&root)).unwrap();
    let hold = Hold { phase: HoldPhase::Held, store: Some(store.into()), ..Hold::opening(2) };
    service.shared.lock().holds.insert(key.clone(), hold);
    assert!(!service.is_idle());
    service.shared.lock().holds.remove(&key);
    assert!(service.is_idle());
    let runner = Runner { repo: "/held".into(), lane: Lane::Base, root: "/held".into(), folder: None };
    service.shared.lock().live_runners.insert(runner.clone());
    assert!(!service.is_idle());
    service.shared.lock().live_runners.remove(&runner);
    service.shared.lock().queue.enqueue(JobKind::Open, "/held", None, &[]).unwrap();
    assert!(!service.is_idle());
}
