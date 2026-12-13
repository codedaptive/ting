use super::*;

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_u3_a_bare_call_names_no_free_function_it_does_not_bring_into_scope", || {
        // fork name-matcher.ts:29181 (isRustNameInScope): `helper()` without a `use` names no function of another module.
        let g = index_crate(&[
            ("src/util.rs", "pub fn helper() {}\n"),
            (
                "src/main.rs",
                "mod util;\nfn caller() {\n    helper();\n}\n",
            ),
        ]);
        assert!(
            !g.call_targets("src/main.rs", "caller")
                .contains(&"helper".to_string()),
            "{:?}",
            g.call_targets("src/main.rs", "caller")
        );
    }),
    ("rit_u3_a_bare_call_names_no_method_of_its_name_in_another_module", || {
        // fork name-matcher.ts:5964-5967,29206 (isRustGoCallTarget): a bare `take()` cannot name `Buf::take`.
        let g = index_crate(&[
            (
                "src/buf.rs",
                "pub struct Buf;\nimpl Buf {\n    pub fn take(&self) {}\n}\n",
            ),
            ("src/main.rs", "mod buf;\nfn caller() {\n    take();\n}\n"),
        ]);
        assert!(
            !g.call_targets("src/main.rs", "caller")
                .contains(&"Buf::take".to_string()),
            "{:?}",
            g.call_targets("src/main.rs", "caller")
        );
    }),
    ("rit_u3_an_unread_shadow_of_a_project_type_guesses_by_the_method_name", || {
        // fork name-matcher.ts:21794-21829: `let heap = spare();` shadows the `TopKHeap` of line 10 (written `let heap=`,
        // the spelling fork name-matcher.ts:20264 reads) without a type, so
        // that type is discarded and the call is left to the name strategies, which find the one `frobnicate`.
        let g = index_main(
            r#"pub struct TopKHeap;
impl TopKHeap {
    pub fn new() -> Self { TopKHeap }
}
pub struct Widget;
impl Widget {
    pub fn frobnicate(&self) {}
}
pub fn caller() {
    let heap= TopKHeap::new();
    let heap = spare();
    heap.frobnicate();
}
"#,
        );
        assert_eq!(callers_of(&g, "Widget::frobnicate"), ["caller"]);
    }),
    ("rit_u3_an_unread_shadow_of_an_external_type_names_no_project_method", || {
        // fork name-matcher.ts:21827-21828: the earlier `Vec` (written `let heap=`, the spelling of name-matcher.ts:20264)
        // is an outside type, so the unread shadow rejects the call.
        let g = index_main(
            r#"pub struct Widget;
impl Widget {
    pub fn frobnicate(&self) {}
}
pub fn caller() {
    let heap= Vec::new();
    let heap = spare();
    heap.frobnicate();
}
"#,
        );
        assert_eq!(callers_of(&g, "Widget::frobnicate"), Vec::<String>::new());
    }),
];
