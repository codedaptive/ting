// codechi:test zut
use std::cell::Cell;
use std::sync::Arc;

use super::shadow_cache::ShadowCache;
use super::shadowed_reads::ShadowedReads;
use crate::database::base::store_error::StoreError;

#[test]
fn patch_through_builds_only_for_uncovered_reads() {
    for (case, writes, expected_builds, expected_patches) in [
        ("successive", 10, 1, 10),
        ("foreign commit", 1, 2, 0),
        ("rollback", 1, 2, 0),
        ("reader", 1, 1, 1),
    ] {
        let cache = ShadowCache::new();
        let builds = Cell::new(0);
        let mut patches = 0;
        let build = || {
            builds.set(builds.get() + 1);
            Ok(ShadowedReads::new(Default::default(), Vec::new(), Default::default(), Default::default()))
        };
        let mut current = cache.get_or_build((vec![1], 1), build).unwrap();
        for revision in 1..=writes {
            let reader = (case == "reader").then(|| Arc::clone(&current));
            let next = (vec![1], revision + 1);
            let result = cache.patch_through(
                current,
                |_| if case == "rollback" { Err(StoreError::ReadOnly) } else { Ok(revision) },
                || (case != "foreign commit").then_some(next.clone()),
                || Ok(|mut owned: ShadowedReads| {
                    patches += 1;
                    owned.paths.insert(revision.to_string());
                    Ok(owned)
                }),
            );
            if case == "rollback" {
                assert!(matches!(result, Err(StoreError::ReadOnly)));
                assert!(cache.hit(&(vec![1], revision)).is_none());
            } else {
                assert_eq!(result.unwrap(), revision);
            }
            let key = if case == "rollback" { (vec![1], revision) } else { next };
            current = cache.get_or_build(key, build).unwrap();
            assert_eq!(builds.get(), expected_builds, "{case} at {revision}");
            if let Some(reader) = reader {
                assert!(reader.paths.is_empty());
                assert!(current.paths.contains("1"));
            }
        }
        assert_eq!(patches, expected_patches, "{case}");
    }
}
