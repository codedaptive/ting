//! Groups 1-7: StoreContext's indexed-first answers over the real Store catalogue.

use super::{disk_probes, file_exists_hits, indexed};
use ::resolve_base_model::context::ResolutionContext;
use ::resolve_base_store::{MemoBounds, StoreContext};

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_store_context_groups_held_file_list_answers_without_a_memo_hit", || {
        let t = indexed(&["src/a.ts"]);
        let ctx = StoreContext::new(&t.store, t.root());
        assert_eq!(ctx.get_all_files(), ["src/a.ts"]);
        assert!(ctx.file_exists("src/a.ts"));
        assert!(!ctx.file_exists("src/b.ts"));
        assert_eq!(file_exists_hits(&ctx), 0);
        assert!(ctx.errors.take().is_none());
    }),
    ("rit_store_context_groups_file_list_is_read_once_when_not_held", || {
        let t = indexed(&["src/a.ts"]);
        let ctx = StoreContext::new(&t.store, t.root());
        assert!(ctx.file_exists("src/a.ts"));
        assert!(!ctx.file_exists("src/b.ts"));
        assert_eq!(ctx.profile().reads["all_files"].calls, 1);
        assert_eq!(file_exists_hits(&ctx), 0);
        assert!(ctx.errors.take().is_none());
    }),
    ("rit_store_context_groups_memos_off_do_not_use_a_missing_indexed_file", || {
        let t = indexed(&["src/a.ts"]);
        assert!(!t.root().join("src/a.ts").exists());
        let ctx = StoreContext::with_memo_bounds(&t.store, t.root(), MemoBounds::none());
        assert!(!ctx.file_exists("src/a.ts"));
        assert!(ctx.errors.take().is_none());
    }),
    ("rit_store_context_groups_indexed_file_missing_on_disk_still_exists", || {
        let t = indexed(&["src/a.ts"]);
        assert!(!t.root().join("src/a.ts").exists());
        let ctx = StoreContext::new(&t.store, t.root());
        assert!(ctx.file_exists("src/a.ts"));
        assert!(ctx.errors.take().is_none());
    }),
    ("rit_store_context_groups_backslash_query_matches_indexed_slashes", || {
        let t = indexed(&["src/a.ts"]);
        let ctx = StoreContext::new(&t.store, t.root());
        assert!(ctx.file_exists(r"src\a.ts"));
        assert!(ctx.errors.take().is_none());
    }),
    ("rit_store_context_groups_indexed_outside_path_answers_before_lexical_guard", || {
        let t = indexed(&["../outside.ts"]);
        assert!(!t.root().join("../outside.ts").exists());
        let ctx = StoreContext::new(&t.store, t.root());
        assert!(ctx.file_exists("../outside.ts"));
        assert!(ctx.errors.take().is_none());
    }),
    ("rit_store_context_groups_known_path_skips_disk_and_second_query_hits_memo", || {
        let t = indexed(&["src/a.ts"]);
        let ctx = StoreContext::new(&t.store, t.root());
        assert!(ctx.file_exists("src/a.ts"));
        assert_eq!(disk_probes(&ctx), 0);
        assert_eq!(file_exists_hits(&ctx), 0);
        assert!(ctx.file_exists("src/a.ts"));
        assert_eq!(file_exists_hits(&ctx), 1);
        assert_eq!(disk_probes(&ctx), 0);
        assert!(ctx.errors.take().is_none());
    }),
];
