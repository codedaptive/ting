use super::*;

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_u3_a_std_named_call_on_a_tuple_receiver_names_no_project_method", || {
        // fork name-matcher.ts:5970 (isRustGoCallTarget): a tuple's method is no named type's, whatever its name.
        let g = index_main(
            r#"pub struct Pool;
impl Pool { pub fn len(&self) -> usize { 0 } }
pub fn caller(v: Vec<u8>) -> usize { (v, 2).len() }
"#,
        );
        assert_eq!(callers_of(&g, "Pool::len"), Vec::<String>::new());
    }),
    ("rit_u3_a_std_named_call_on_a_receiver_sharing_the_owners_word_reaches_the_method", || {
        // fork name-matcher.ts:5979: `pool.len()` keeps Pool's `len`, since the receiver shares the owner's word.
        let g = index_main(
            r#"pub struct Pool;
impl Pool { pub fn len(&self) -> usize { 0 } }
pub fn make_pool() -> Pool { Pool }
pub fn caller() -> usize {
    let pool = make_pool();
    pool.len()
}
"#,
        );
        assert_eq!(callers_of(&g, "Pool::len"), ["caller"]);
    }),
    ("rit_u3_a_std_named_call_on_an_unrelated_receiver_names_no_project_method", || {
        // fork name-matcher.ts:5979: `list.len()` does not share Pool's word, so Pool's `len` is no candidate.
        let g = index_main(
            r#"pub struct Pool;
impl Pool { pub fn len(&self) -> usize { 0 } }
pub fn make_list() -> Vec<u8> { Vec::new() }
pub fn caller() -> usize {
    let list = make_list();
    list.len()
}
"#,
        );
        assert_eq!(callers_of(&g, "Pool::len"), Vec::<String>::new());
    }),
    ("rit_u3_a_std_named_call_on_self_keeps_the_types_own_method", || {
        // fork name-matcher.ts:5979: a `self` receiver keeps its std-named method whatever the name.
        let g = index_main(
            r#"pub struct Pool;
impl Pool {
    pub fn len(&self) -> usize { 0 }
    pub fn grow(&self) -> usize { self.len() }
}
"#,
        );
        assert_eq!(callers_of(&g, "Pool::len"), ["grow"]);
    }),
    ("rit_u3_a_project_type_chain_with_a_std_named_method_reaches_it", || {
        // fork name-matcher.ts:29786-29792 (matchScopedCallChain): `Pool::new().len()` names Pool's own `len`, though `len`
        // is a std name; only the owner-named guess needs the receiver check.
        let g = index_main(
            r#"pub struct Pool;
impl Pool {
    pub fn new() -> Pool { Pool }
    pub fn len(&self) -> usize { 0 }
}
pub fn caller() -> usize { Pool::new().len() }
"#,
        );
        assert_eq!(callers_of(&g, "Pool::len"), ["caller"]);
    }),
    ("rit_u3_a_path_chain_reaches_its_method_in_another_module", || {
        // fork name-matcher.ts:29786-29792: `util::Foo::new().bar()` reaches the `Foo::bar` of the module it names (line 4).
        // fork name-matcher.ts:11172-11258 at 4fdda779 (rustPathTarget): `util::Foo::new` is a 3-segment typed call path,
        // walked to util's `Foo`, then its member `new` (line 3). No fork test pins this list; the trace of that code is
        // the evidence.
        let g = index_crate(&[
            ("src/util.rs", FOO),
            (
                "src/main.rs",
                "mod util;\nfn caller() {\n    util::Foo::new().bar();\n}\n",
            ),
        ]);
        assert_eq!(
            g.calls_at("src/main.rs", "caller"),
            ["src/util.rs@3", "src/util.rs@4"]
        );
    }),
    ("rit_u3_a_bare_call_reaches_a_free_function_imported_into_scope", || {
        // fork rust-use-call.test.ts: a `use` brings the free function into scope, so the bare call reaches it.
        let g = index_crate(&[
            ("src/util.rs", "pub fn helper() {}\n"),
            (
                "src/main.rs",
                "mod util;\nuse util::helper;\nfn caller() {\n    helper();\n}\n",
            ),
        ]);
        assert!(
            g.call_targets("src/main.rs", "caller")
                .contains(&"helper".to_string()),
            "{:?}",
            g.call_targets("src/main.rs", "caller")
        );
    }),
];
