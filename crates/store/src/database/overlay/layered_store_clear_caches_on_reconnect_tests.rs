// codechi:test zit
use crate::database::test_store::seeded;
use crate::LayeredStore;

#[test]
fn zit_shadow_cache_survives_only_until_overlay_reconnect() {
    let (dir, base) = seeded("cache-reconnect");
    let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
    for (reconnect, hit) in [(false, true), (true, false), (false, true)] {
        let shadow = layer.shadowed_reads().unwrap();
        let key = layer.shadow_cache.key_of(&shadow).unwrap();
        if reconnect {
            layer.overlay.reconnect().unwrap();
        }
        layer.clear_caches_on_reconnect();
        assert_eq!(layer.shadow_cache.hit(&key).is_some(), hit, "reconnect={reconnect}");
    }
}
