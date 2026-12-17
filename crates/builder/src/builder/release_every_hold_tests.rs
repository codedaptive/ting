// codechi:test zit
//! Tests of `release_every_hold` on an idle service, holds put in its state by hand: none owns a store or `writer.pid`,
//! so each release only drops the hold.

use super::builder_test_support::idle_shared;
use super::hold::Hold;
use super::hold_key::HoldKey;
use super::release_every_hold::release_every_hold;

#[test]
fn release_every_hold_drops_each_folder_of_the_root_and_no_other_root() {
    let (shared, _) = idle_shared("release-every-hold");
    let held = |root: &str, folder: Option<&str>| HoldKey { root: root.into(), folder: folder.map(str::to_owned) };
    {
        let mut state = shared.lock();
        let keys = [held("/r", None), held("/r", Some("cg-alt")), held("/other", None)];
        for (generation, key) in (1..).zip(keys) {
            state.holds.insert(key, Hold::opening(generation));
        }
    }
    release_every_hold(&shared, "/r");
    assert_eq!(shared.lock().holds.keys().cloned().collect::<Vec<_>>(), vec![held("/other", None)]);
}
