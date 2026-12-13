use super::{fixture::Indexed, ASTRO_FILES, CONTROLLER, CONTROLLER_FILE, GRADLE};
use ::index_status::{FRAMEWORKS_AT_INDEX_KEY, RESOLVER_FRAMEWORKS_AT_INDEX_KEY};

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_index_framework_handoff_detects_spring_and_astro_but_not_a_plain_repo", || {
        let spring = Indexed::new(
            "rit-detect-spring",
            &[("build.gradle", GRADLE), (CONTROLLER_FILE, CONTROLLER)],
        );
        let astro = Indexed::new("rit-detect-astro", ASTRO_FILES);
        let plain = Indexed::new(
            "rit-detect-plain",
            &[
                ("package.json", r#"{"name":"plain","private":true}"#),
                ("src/plain.ts", "export function plain() { return 1; }\n"),
            ],
        );
        // Both halves of the real index handoff: detected names used for extraction and names retained for resolution.
        for (index, expected) in [
            (&spring, "[\"spring\"]"),
            (&astro, "[\"astro\"]"),
            (&plain, "[]"),
        ] {
            for key in [FRAMEWORKS_AT_INDEX_KEY, RESOLVER_FRAMEWORKS_AT_INDEX_KEY] {
                assert_eq!(
                    index.store.metadata(key).unwrap().as_deref(),
                    Some(expected),
                    "{key}"
                );
            }
        }
    }),
];
