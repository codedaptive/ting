// codechi:test rit
use super::rust_path_target::rust_path_target;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::RustCaller;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;
use ::shared::{Language, NodeKind};
use ::resolve_base::test_support::uref;
use ::resolve_base::types::UnresolvedRef;
use crate::test_support::rust_project;

const CALLS: ReferenceKind = ReferenceKind::Edge(EdgeKind::Calls);

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_crate_path_names_the_modules_item_and_is_remembered() {
    let p = RustCaller::new();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &p.ctx, memo: &memo };
    let r = p.at("crate::util::other", CALLS, 14, 12);
    let want = p.named("src/util.rs", "other").id;
    assert_eq!(rust_path_target(&r, cx).map(|n| n.id), Some(want.clone()));
    assert_eq!(rust_path_target(&r, cx).map(|n| n.id), Some(want));
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn no_module_by_that_name_or_a_type_no_use_binds_is_none() {
    let p = RustCaller::new();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &p.ctx, memo: &memo };
    assert!(rust_path_target(&p.at("crate::nowhere::other", CALLS, 14, 12), cx).is_none());
    assert!(rust_path_target(&p.at("Mode::new", CALLS, 14, 12), cx).is_none());
    assert!(rust_path_target(&p.at("take", CALLS, 7, 4), cx).is_none());
}

const PATH_CALLER: &str = concat!(
    "use crate::storage::Storage;\n",
    "use crate::core::clients::SERVER_NAME;\n",
    "fn run() {\n",
    "    use crate::core::service;\n",
    "    service::register();\n",
    "}\n",
    "fn outside() {\n",
    "    service::register();\n",
    "}\n",
    "fn alias() {\n",
    "    use crate::b as a;\n",
    "    a::take();\n",
    "}\n",
    "fn shadow() {\n",
    "    use crate::core::service;\n",
    "    {\n",
    "        mod service {}\n",
    "        service::register();\n",
    "    }\n",
    "}\n",
    "fn typed() {\n",
    "    crate::content::Store::put();\n",
    "    Storage::row_store();\n",
    "    crate::audit::Value::Bitmap(0);\n",
    "    Widget::new();\n",
    "    Self::new();\n",
    "    let _ = crate::content::Store::put;\n",
    "    crate::content::Other::put();\n",
    "    let _ = crate::core::clients::SERVER_NAME;\n",
    "    crate::core::clients::CURRENT_VERSION();\n",
    "}\n",
    "fn grouped() {\n",
    "    use crate::core::{service, clients};\n",
    "    service::register();\n",
    "    clients::register();\n",
    "}\n",
);

fn path_fixture() -> RustCaller {
    RustCaller {
        ctx: rust_project(&[
            ("Cargo.toml", "[package]\nname = \"app\"\n"),
            ("src/lib.rs", "pub mod core; pub mod content; pub mod storage; pub mod audit; pub mod b; mod caller;\n"),
            ("src/core/mod.rs", "pub mod clients; pub mod service;\n"),
            ("src/core/clients.rs", "pub const SERVER_NAME: &str = \"x\";\npub static CURRENT_VERSION: u32 = 1;\n"),
            ("src/core/service.rs", "pub fn register() {}\n"),
            ("src/b.rs", "pub fn take() {}\n"),
            ("src/content.rs", "pub struct Store;\nimpl Store { pub fn put() {} pub const NAME: u32 = 0; }\npub struct Other;\nmod nested { pub struct Other; impl Other { pub fn put() {} } }\n"),
            ("src/storage.rs", "pub struct Storage;\nimpl Storage { pub fn row_store() {} }\n"),
            ("src/audit.rs", "pub enum Value { Bitmap(u32) }\n"),
            ("src/caller.rs", PATH_CALLER),
        ]),
    }
}

fn path_ref(name: &str, kind: ReferenceKind, line: u32, column: u32) -> UnresolvedRef {
    let mut r = uref("caller", name, kind, "src/caller.rs", Language::Rust, line);
    r.column = column;
    r
}

fn path_answer(p: &RustCaller, r: UnresolvedRef) -> Option<(String, String, u32)> {
    let memo = RustMemo::default();
    rust_path_target(&r, RustCx { ctx: &p.ctx, memo: &memo })
        .map(|n| (n.file_path, n.name, n.start_line))
}

// name-matcher.ts:11146-11150 — module constants are extracted as variables.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn an_imports_path_reaches_a_module_constant_extracted_as_a_variable() {
    let p = path_fixture();
    assert_eq!(p.named("src/core/clients.rs", "SERVER_NAME").kind, NodeKind::Variable);
    assert_eq!(
        path_answer(&p, path_ref("crate::core::clients::SERVER_NAME", ReferenceKind::Edge(EdgeKind::Imports), 2, 4)),
        Some(("src/core/clients.rs".into(), "SERVER_NAME".into(), 1)),
    );
}

// name-matcher.ts:11146-11150 — module variables are path items for references too.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_references_path_reaches_a_module_constant_extracted_as_a_variable() {
    let p = path_fixture();
    assert_eq!(
        path_answer(&p, path_ref("crate::core::clients::SERVER_NAME", ReferenceKind::Edge(EdgeKind::References), 29, 12)),
        Some(("src/core/clients.rs".into(), "SERVER_NAME".into(), 1)),
    );
}

// name-matcher.ts:11146-11150 — the call path also accepts a module static.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_call_path_reaches_a_module_static() {
    let p = path_fixture();
    assert_eq!(
        path_answer(&p, path_ref("crate::core::clients::CURRENT_VERSION", CALLS, 30, 4)),
        Some(("src/core/clients.rs".into(), "CURRENT_VERSION".into(), 2)),
    );
}

// name-matcher.ts:11146-11150 — an impl constant is not a module's own path item.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn an_imports_path_to_an_impl_constant_is_none() {
    let p = path_fixture();
    assert_eq!(path_answer(&p, path_ref("crate::content::Store::NAME", ReferenceKind::Edge(EdgeKind::Imports), 2, 4)), None);
}

// name-matcher.ts:11179-11185,11247-11251 — typed calls resolve inherent members.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_fully_qualified_call_path_reaches_the_types_inherent_method() {
    let p = path_fixture();
    assert_eq!(
        path_answer(&p, path_ref("crate::content::Store::put", CALLS, 22, 4)),
        Some(("src/content.rs".into(), "put".into(), 2)),
    );
}

// name-matcher.ts:11183-11185,11232-11235 — a visible type use supplies a two-segment owner.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_call_through_a_type_a_use_imports_reaches_its_method() {
    let p = path_fixture();
    assert_eq!(
        path_answer(&p, path_ref("Storage::row_store", CALLS, 23, 4)),
        Some(("src/storage.rs".into(), "row_store".into(), 2)),
    );
}

// name-matcher.ts:11275-11283 — a typed call can name an enum variant.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_typed_call_path_reaches_an_enum_variant() {
    let p = path_fixture();
    assert_eq!(
        path_answer(&p, path_ref("crate::audit::Value::Bitmap", CALLS, 24, 4)),
        Some(("src/audit.rs".into(), "Bitmap".into(), 1)),
    );
}

// name-matcher.ts:11183-11185 — a bare type needs a visible project use.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_call_through_a_type_no_use_binds_is_none() {
    let p = path_fixture();
    assert_eq!(path_answer(&p, path_ref("Widget::new", CALLS, 25, 4)), None);
}

// name-matcher.ts:11183-11185 — Self is not a typed path owner here.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_self_type_call_path_is_none() {
    let p = path_fixture();
    assert_eq!(path_answer(&p, path_ref("Self::new", CALLS, 26, 4)), None);
}

// name-matcher.ts:11183-11185 — typed references do not resolve as calls.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_typed_path_used_as_a_reference_is_none() {
    let p = path_fixture();
    assert_eq!(path_answer(&p, path_ref("crate::content::Store::put", ReferenceKind::Edge(EdgeKind::References), 27, 12)), None);
}

// name-matcher.ts:11287-11295 — a namesake's impl is not the requested type's impl.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_method_of_a_namesake_types_impl_is_never_the_named_types() {
    let p = path_fixture();
    assert_eq!(path_answer(&p, path_ref("crate::content::Other::put", CALLS, 28, 4)), None);
}

// name-matcher.ts:11192-11215 — expand a function-local module use.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_function_local_module_use_resolves_its_call() {
    let p = path_fixture();
    assert_eq!(
        path_answer(&p, path_ref("service::register", CALLS, 5, 4)),
        Some(("src/core/service.rs".into(), "register".into(), 1)),
    );
}

// name-matcher.ts:11192-11221 — a local use is invisible in another function, including after memoization.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_function_local_module_use_is_invisible_in_another_function_even_after_memoization() {
    let p = path_fixture();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &p.ctx, memo: &memo };
    let _ = rust_path_target(&path_ref("service::register", CALLS, 5, 4), cx);
    assert_eq!(rust_path_target(&path_ref("service::register", CALLS, 8, 4), cx), None);
}

// name-matcher.ts:11203-11211 — a local renamed use expands to its project path.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_function_local_renamed_module_use_resolves_to_its_project_path() {
    let p = path_fixture();
    assert_eq!(
        path_answer(&p, path_ref("a::take", CALLS, 12, 4)),
        Some(("src/b.rs".into(), "take".into(), 1)),
    );
}

// name-matcher.ts:11195-11201,11219-11221 — a nearer block mod shadows the local use.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_nearer_block_mod_shadows_the_function_local_use() {
    let p = path_fixture();
    assert_eq!(path_answer(&p, path_ref("service::register", CALLS, 18, 8)), None);
}

// name-matcher.ts:11192-11215 — a brace group's binding in a function body expands like a plain local use.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_function_local_brace_group_use_resolves_its_call() {
    let p = path_fixture();
    assert_eq!(
        path_answer(&p, path_ref("service::register", CALLS, 34, 4)),
        Some(("src/core/service.rs".into(), "register".into(), 1)),
    );
}

// name-matcher.ts:11203-11211 — each name a brace group binds expands to its own path, never a sibling's.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_brace_group_name_expands_to_its_own_path_not_a_siblings() {
    let p = path_fixture();
    assert_eq!(path_answer(&p, path_ref("clients::register", CALLS, 35, 4)), None);
}
