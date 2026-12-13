//! Fork rust-impl-in-fn-body.test.ts (f2b04c92): an `impl Trait for Type` written inside a function body implements the trait
//! as a top-level impl does (the type gets its `implements` edge, and the trait's methods reach the impl's). The type an
//! impl implements is found lexically: the enclosing fn is searched first, then the module, and a type local to one fn
//! is never visible to an impl outside it.
//!
//! The fork's `implemented(cg, qualifiedName)` is read here as `implemented` by struct name and start line, so a
//! fn-local struct and a module struct of one name are told apart by line, not by qualified-name spelling. The fork's
//! `reached(cg, method)` is `reached` of the trait method at a file and line.
//!
//! Not ported: the three `it.todo` known limits (fork lines 240, 242 and 244). A `todo` states a limit with no assertion
//! in the fork, so there is nothing to port; the limits are listed here so the mapping is complete.
//!
//! Seven asserted contracts are ignored for kernel known difference 11: upstream 2008e2f3 lacks fork 68449718.
//! Their assertions are preserved for the kernel subtree pull; the top-level impl control remains active.

use crate::support::e2e::Graph;
use ::shared_model::EdgeKind;
use ::shared_model::NodeKind;

const CARGO: &str = "[package]\nname = \"locals\"\nversion = \"0.1.0\"\nedition = \"2021\"\n";

const FILES: &[(&str, &str)] = &[
    ("Cargo.toml", CARGO),
    (
        "src/lib.rs",
        "pub mod m;\npub mod top;\npub mod inner;\n\npub trait Plain {\n    fn plain(&self);\n}\n",
    ),
    ("src/m.rs", "pub trait Deep {\n    fn deep(&self);\n}\n"),
    (
        "src/top.rs",
        "pub struct Top;\n\nimpl crate::m::Deep for Top {\n    fn deep(&self) {}\n}\n",
    ),
    (
        "src/inner/mod.rs",
        "pub mod child;\n\npub trait Sup {\n    fn sup(&self);\n}\n",
    ),
    (
        "src/inner/child.rs",
        r#"use crate::Plain;

pub fn host() {
    struct ByName;
    impl Plain for ByName {
        fn plain(&self) {}
    }

    struct ByCratePath;
    impl crate::m::Deep for ByCratePath {
        fn deep(&self) {}
    }

    struct BySuper;
    impl super::Sup for BySuper {
        fn sup(&self) {}
    }
}
"#,
    ),
];

/// The traits the struct `name` declared at `line` implements, by trait name, sorted (the fork's `implemented`).
fn implemented(g: &Graph, name: &str, line: u32) -> Vec<String> {
    let mut out: Vec<String> = g
        .out_of(
            |n| n.kind == NodeKind::Struct && n.name == name && n.start_line == line,
            &[EdgeKind::Implements],
        )
        .into_iter()
        .map(|(_, t)| t.name.clone())
        .collect();
    out.sort();
    out
}

/// `file@line` of each target the trait method `name` at `file`:`line` reaches over any edge, sorted (the fork's
/// `reached`).
fn reached(g: &Graph, file: &str, name: &str, line: u32) -> Vec<String> {
    let mut out: Vec<String> = g
        .out_of(
            |n| {
                n.kind == NodeKind::Method
                    && n.name == name
                    && n.file_path == file
                    && n.start_line == line
            },
            &[],
        )
        .into_iter()
        .map(|(_, t)| format!("{}@{}", t.file_path, t.start_line))
        .collect();
    out.sort();
    out
}

/// A one-file crate: `src/lib.rs` holds `pub trait T` (lines 1-3) and a blank line, then `body`, which starts at line 5.
fn one_file(body: &str) -> Graph {
    let lib = format!("pub trait T {{\n    fn run(&self);\n}}\n\n{body}");
    Graph::index(&[("Cargo.toml", CARGO), ("src/lib.rs", lib.as_str())])
}

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_control_a_top_level_impl_crate_m_deep_for_top_implements_deep", || {
        // fork :100-108.
        // `pub struct Top;` is top.rs line 1 (the fork's `implemented(cg, 'Top')`).
        let g = Graph::index(FILES);
        assert_eq!(implemented(&g, "Top", 1), ["Deep"]);
    }),
];

pub(crate) const IGNORED: &[crate::Case] = &[
    // Ignored: "kernel: known difference 11, upstream lacks fork 68449718; re-enable at the kernel subtree pull"
    ("rit_impl_plain_for_by_name_in_a_fn_body_implements_plain", || {
        // fork :110-118: `impl Plain for ByName` (child.rs:5) implements Plain; `Plain::plain` (lib.rs:6) reaches it (6).
        let g = Graph::index(FILES);
        assert_eq!(implemented(&g, "ByName", 4), ["Plain"]);
        assert!(
            reached(&g, "src/lib.rs", "plain", 6).contains(&"src/inner/child.rs@6".to_string()),
            "{:?}",
            reached(&g, "src/lib.rs", "plain", 6)
        );
    }),
    // Ignored: "kernel: known difference 11, upstream lacks fork 68449718; re-enable at the kernel subtree pull"
    ("rit_impl_crate_m_deep_for_by_crate_path_in_a_fn_body_implements_deep", || {
        // fork :120-128: `impl crate::m::Deep for ByCratePath` (child.rs:10) implements Deep; `Deep::deep` (m.rs:2) reaches
        // it (child.rs:11) and `Top`'s impl (top.rs:4).
        let g = Graph::index(FILES);
        assert_eq!(implemented(&g, "ByCratePath", 9), ["Deep"]);
        let reach = reached(&g, "src/m.rs", "deep", 2);
        for target in ["src/inner/child.rs@11", "src/top.rs@4"] {
            assert!(reach.contains(&target.to_string()), "{target} in {reach:?}");
        }
    }),
    // Ignored: "kernel: known difference 11, upstream lacks fork 68449718; re-enable at the kernel subtree pull"
    ("rit_impl_super_sup_for_by_super_in_a_fn_body_implements_sup", || {
        // fork :130-138: `impl super::Sup for BySuper` (child.rs:15) implements Sup; `Sup::sup` (inner/mod.rs:4) reaches it (16).
        let g = Graph::index(FILES);
        assert_eq!(implemented(&g, "BySuper", 14), ["Sup"]);
        let reach = reached(&g, "src/inner/mod.rs", "sup", 4);
        assert!(
            reach.contains(&"src/inner/child.rs@16".to_string()),
            "{reach:?}"
        );
    }),
    // Ignored: "kernel: known difference 11, upstream lacks fork 68449718; re-enable at the kernel subtree pull"
    ("rit_a_fn_local_type_shadows_a_module_level_namesake_for_its_impl", || {
        // fork :156-171: `impl T for Local` inside `host` takes host's `struct Local` (line 8), not the module's (5).
        let g = one_file(
            "pub struct Local;\n\npub fn host() {\n    struct Local;\n    impl T for Local {\n        fn run(&self) {}\n    }\n}\n",
        );
        assert_eq!(implemented(&g, "Local", 5), Vec::<String>::new());
        assert_eq!(implemented(&g, "Local", 8), ["T"]);
    }),
    // Ignored: "kernel: known difference 11, upstream lacks fork 68449718; re-enable at the kernel subtree pull"
    ("rit_an_earlier_fns_local_type_does_not_take_a_top_level_impl", || {
        // fork :177-197: `early`'s local `Other` (line 6) is not the `Other` the top-level impl (line 11) names (line 9).
        let g = one_file(
            "pub fn early() {\n    struct Other;\n}\n\npub struct Other;\n\nimpl T for Other {\n    fn run(&self) {}\n}\n",
        );
        assert_eq!(implemented(&g, "Other", 6), Vec::<String>::new());
        assert_eq!(implemented(&g, "Other", 9), ["T"]);
    }),
    // Ignored: "kernel: known difference 11, upstream lacks fork 68449718; re-enable at the kernel subtree pull"
    ("rit_an_impl_inside_a_fn_for_a_module_level_type_implements_the_trait", || {
        // fork :199-216: `impl T for Top` inside `wire` (line 8) implements the module's `Top` (line 5).
        let g = one_file(
            "pub struct Top;\n\npub fn wire() {\n    impl T for Top {\n        fn run(&self) {}\n    }\n}\n",
        );
        assert_eq!(implemented(&g, "Top", 5), ["T"]);
    }),
    // Ignored: "kernel: known difference 11, upstream lacks fork 68449718; re-enable at the kernel subtree pull"
    ("rit_a_path_qualified_implementing_type_names_the_module_level_type_never_a_fn_local_namesake", || {
        // fork :218-237: `impl T for crate::Local` inside `host` takes the module's `Local` (line 5), not host's (line 8).
        let g = one_file(
            "pub struct Local;\n\npub fn host() {\n    struct Local;\n    impl T for crate::Local {\n        fn run(&self) {}\n    }\n}\n",
        );
        assert_eq!(implemented(&g, "Local", 8), Vec::<String>::new());
        assert_eq!(implemented(&g, "Local", 5), ["T"]);
    }),
];
