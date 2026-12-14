//! `StoreContext::new`: a fresh context reads files under the root it is given and holds no error and no names.

use ::resolve_base_model::context::ResolutionContext;
use ::resolve_base_store::StoreContext;

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_a_new_context_reads_under_its_root_and_holds_nothing", || {
        let t = crate::support::temp_store("new");
        t.write("a.txt", "x");
        let ctx = StoreContext::new(&t.store, t.root());
        assert_eq!(ctx.read_file("a.txt").as_deref(), Some("x"));
        assert!(ctx.errors.take().is_none());
        assert!(ctx.get_unresolved_supertype_names("any").is_empty());
    }),
];
