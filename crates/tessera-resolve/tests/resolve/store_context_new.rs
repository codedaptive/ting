//! `StoreContext::new`: a fresh context reads files under the root it is given and holds no error and no names.

use ::resolve_base::context::ResolutionContext;
use ::resolve_base::store_context::StoreContext;
use ::resolve_base::test_support::TempStore;

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_a_new_context_reads_under_its_root_and_holds_nothing", || {
        let t = TempStore::new("new");
        t.write("a.txt", "x");
        let ctx = StoreContext::new(&t.store, t.root());
        assert_eq!(ctx.read_file("a.txt").as_deref(), Some("x"));
        assert!(ctx.take_error().is_none());
        assert!(ctx.get_unresolved_supertype_names("any").is_empty());
    }),
];
