// codechi:test zut
use std::collections::{BTreeSet, HashSet};
use std::sync::{mpsc, Arc};
use std::thread;

use super::shadow_cache::{ShadowCache, ShadowKey};
use super::shadowed_reads::ShadowedReads;

fn shadow(path: &str) -> ShadowedReads {
    ShadowedReads::new(BTreeSet::from([path.to_owned()]), Vec::new(), HashSet::new(), HashSet::new())
}

fn held_path(cache: &ShadowCache, key: ShadowKey) -> Option<String> {
    cache.hit(&key).map(|held| held.paths.iter().next().unwrap().clone())
}

#[test]
fn get_or_build_builds_without_the_lock_and_keeps_only_the_newest_key() {
    let rows: [(&str, Option<ShadowKey>, ShadowKey, ShadowKey, &str); 6] = [
        ("empty cache takes the build", None, (vec![1], 5), (vec![1], 5), "built"),
        ("older content revision is replaced", Some((vec![1], 4)), (vec![1], 5), (vec![1], 5), "built"),
        ("same content, older chain is replaced", Some((vec![1], 5)), (vec![2], 5), (vec![2], 5), "built"),
        ("newer base under same middle stays", Some((vec![1, 3], 5)), (vec![1, 2], 5), (vec![1, 3], 5), "raced"),
        ("newer content revision stays", Some((vec![1], 6)), (vec![1], 5), (vec![1], 6), "raced"),
        ("same key keeps the first stored", Some((vec![1], 5)), (vec![1], 5), (vec![1], 5), "raced"),
    ];
    for (case, raced, key, want_key, want_path) in rows {
        let cache = ShadowCache::new();
        let expect_returned = if raced.as_ref() == Some(&key) { "raced" } else { "built" };
        let got = cache
            .get_or_build(key, || {
                if let Some(raced) = raced {
                    cache.keep(raced, Arc::new(shadow("raced")));
                }
                Ok(shadow("built"))
            })
            .unwrap();
        assert_eq!(held_path(&cache, want_key).as_deref(), Some(want_path), "{case}");
        assert!(got.paths.contains(expect_returned), "{case}");
    }
}

#[test]
fn a_build_in_progress_does_not_block_another_thread() {
    let cache = Arc::new(ShadowCache::new());
    cache.keep((vec![1], 1), Arc::new(shadow("first")));
    let (started_tx, started) = mpsc::channel();
    let (release, release_rx) = mpsc::channel::<()>();
    let builder = {
        let cache = Arc::clone(&cache);
        thread::spawn(move || {
            cache
                .get_or_build((vec![1], 2), || {
                    started_tx.send(()).unwrap();
                    release_rx.recv().unwrap();
                    Ok(shadow("second"))
                })
                .unwrap()
        })
    };
    started.recv().unwrap();
    assert_eq!(held_path(&cache, (vec![1], 1)).as_deref(), Some("first"));
    let kept = cache.keep((vec![1], 3), Arc::new(shadow("third")));
    assert!(kept.paths.contains("third"));
    release.send(()).unwrap();
    let built = builder.join().unwrap();
    assert!(built.paths.contains("second"));
    assert_eq!(held_path(&cache, (vec![1], 3)).as_deref(), Some("third"));
    assert!(cache.hit(&(vec![1], 2)).is_none());
}

#[test]
fn clear_removes_the_kept_key() {
    let cache = ShadowCache::new();
    let key = (vec![1], 2);
    cache.keep(key.clone(), Arc::new(shadow("held")));
    assert!(cache.hit(&key).is_some());
    cache.clear();
    assert!(cache.hit(&key).is_none());
}

#[test]
fn take_if_and_key_of_match_only_the_stored_set() {
    let cache = ShadowCache::new();
    let stored = cache.keep((vec![1], 1), Arc::new(shadow("a")));
    let other = Arc::new(shadow("a"));
    assert_eq!(cache.key_of(&stored), Some((vec![1], 1)));
    assert_eq!(cache.key_of(&other), None);
    assert!(!cache.take_if(&other));
    assert!(cache.take_if(&stored));
    assert!(cache.hit(&(vec![1], 1)).is_none());
}

#[test]
fn patched_keys_need_no_build_until_an_unpatched_revision() {
    let cache = ShadowCache::new();
    let mut held = cache.keep((vec![1], 1), Arc::new(shadow("initial")));
    for revision in 2..=11 {
        assert!(cache.take_if(&held));
        held = cache.keep((vec![1], revision), Arc::new(shadow("patched")));
    }
    let builds = std::cell::Cell::new(0);
    let build = || {
        builds.set(builds.get() + 1);
        Ok(shadow("built"))
    };
    cache.get_or_build((vec![1], 11), build).unwrap();
    assert_eq!(builds.get(), 0);
    cache.get_or_build((vec![1], 12), build).unwrap();
    assert_eq!(builds.get(), 1);
}
