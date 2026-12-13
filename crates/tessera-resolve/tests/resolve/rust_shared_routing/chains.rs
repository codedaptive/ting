use super::*;

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_u3_a_bare_call_never_reaches_a_method_of_its_name", || {
        // fork rust-go-call-shape.test.ts: `get(1)` is the free `get`, not `CookieJar::get` (axum's routing `get(h)`).
        let g = index_guard();
        let targets = g.call_targets("src/main.rs", "run");
        assert!(targets.contains(&"get".to_string()), "{targets:?}");
        assert!(
            !targets.contains(&"CookieJar::get".to_string()),
            "{targets:?}"
        );
    }),
    ("rit_u3_a_std_named_chain_on_a_receiver_not_named_after_its_owner_is_no_project_method", || {
        // fork rust-go-call-shape.test.ts: `sym.map(…)` is Option's `map`, not `MutexGuard::map`.
        let g = index_guard();
        assert!(g
            .nodes()
            .iter()
            .any(|n| n.qualified_name == "MutexGuard::map"));
        let targets = g.call_targets("src/main.rs", "run");
        assert!(
            !targets.contains(&"MutexGuard::map".to_string()),
            "{targets:?}"
        );
    }),
    ("rit_u3_a_project_chain_name_keeps_its_method", || {
        // fork rust-go-call-shape.test.ts: `flag("n").short('n')` reaches `Arg::short` (clap's builder chain).
        let g = index_guard();
        let targets = g.call_targets("src/main.rs", "run");
        assert!(targets.contains(&"Arg::short".to_string()), "{targets:?}");
    }),
    ("rit_u3_a_factory_chain_reaches_its_types_method_for_a_concrete_or_self_return", || {
        // resolution.test.ts:5004-5018: `Foo::new().bar()` and `Foo::make().bar()` (a `Self` return) reach `Foo::bar`,
        // never the `Aaa::bar` decoy.
        let g = index_main(FACTORY);
        assert_eq!(callers_of(&g, "Foo::bar"), ["caller"]);
        assert_eq!(callers_of(&g, "Aaa::bar"), Vec::<String>::new());
    }),
    ("rit_u3_a_factory_chain_with_arguments_reaches_its_method", || {
        // resolution.test.ts:5020-5033: `Foo::with(Config).build()` reaches `Foo::build`.
        let g = index_main(FACTORY_ARGS);
        assert_eq!(callers_of(&g, "Foo::build"), ["caller"]);
    }),
    ("rit_u3_a_chain_reaches_a_trait_default_through_conformance_and_not_a_decoy", || {
        // resolution.test.ts:5035-5050: `Foo::new().draw()` reaches the trait's default `Drawable::draw` that `Foo`
        // conforms to, never the `Decoy::draw` namesake.
        let g = index_main(CONFORMANCE);
        assert_eq!(callers_of(&g, "Drawable::draw"), ["caller"]);
        assert_eq!(callers_of(&g, "Decoy::draw"), Vec::<String>::new());
    }),
    ("rit_u3_a_chain_whose_type_and_supertypes_lack_the_method_creates_no_edge", || {
        // resolution.test.ts:5052-5071 (guard): `Foo` has no `only_other`, so the call attaches to no `Other::only_other`.
        let g = index_main(NO_MEMBER);
        assert_eq!(callers_of(&g, "Other::only_other"), Vec::<String>::new());
    }),
    ("rit_u3_a_chain_on_a_std_type_names_no_project_method", || {
        // Control: `Vec::new()` is no project type, so its `.len()` is no `Pool::len`, whatever `Pool` declares.
        let g = index_main(STD_OWNER);
        assert_eq!(callers_of(&g, "Pool::len"), Vec::<String>::new());
    }),
    ("rit_u3_a_chain_continued_on_the_next_line_reaches_its_method", || {
        // fork name-matcher.ts:5880-5891 (rustGoCallShape): a link on a following `.` line belongs to the chain's head.
        let src = r#"struct Foo { _x: i32 }
impl Foo {
    fn new() -> Foo { Foo { _x: 0 } }
    fn bar(&self) {}
}
fn caller() {
    let _v = Foo::new()
        .bar();
}
"#;
        let g = index_main(src);
        assert_eq!(callers_of(&g, "Foo::bar"), ["caller"]);
    }),
    ("rit_u3_a_chain_after_multibyte_text_on_its_line_reaches_its_method", || {
        // fork rust-go-call-shape / kernel UTF-16 columns: the emoji and Cyrillic before the chain do not move it.
        let src = r#"struct Foo { _x: i32 }
impl Foo {
    fn new() -> Foo { Foo { _x: 0 } }
    fn bar(&self) {}
}
fn caller() {
    let crab = "🦀Я"; Foo::new().bar();
}
"#;
        let g = index_main(src);
        assert_eq!(callers_of(&g, "Foo::bar"), ["caller"]);
    }),
];
