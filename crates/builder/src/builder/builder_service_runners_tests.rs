// codechi:test zit
use super::builder_test_support::service;
use crate::{Lane, Runner};

#[test]
fn lists_live_runners_by_repo_then_lane() {
    let (service, _recorded) = service("runner-list");
    let a = Runner { repo: "/a".into(), lane: Lane::Base };
    let layer = Runner { repo: "/a".into(), lane: Lane::Overlay };
    let z = Runner { repo: "/z".into(), lane: Lane::Base };
    service.shared.lock().live_runners.extend([z.clone(), layer.clone(), a.clone()]);
    assert_eq!(service.runners(), [a, layer, z]);
    assert!(!service.is_idle());
    service.shared.lock().live_runners.clear();
}
