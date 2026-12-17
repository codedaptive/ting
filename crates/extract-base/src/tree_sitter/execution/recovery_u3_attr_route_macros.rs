// codechi:test rit
//! Test-only Rocket route-macro references (recovery U3): `routes![…]` and `catchers![…]` in a Rust body name each
//! comma-separated handler path as a reference of the enclosing function, at the path's first token. Pin: f2b04c92
//! src/extraction/tree-sitter.ts extractRustRouteMacro 7233-7276, called from visitFunctionBody 7488.

use super::native_fixture::Native;
use super::observe::extract_checked;
use ::shared::EdgeKind;
use ::shared::ExtractionResult;
use ::shared::Language;
use ::shared::ReferenceKind;

fn rust_native() -> Native {
    Native {
        functions: &["function_item"],
        ..Native::new("rust", Language::Rust)
    }
}

/// The `references` refs from every node named `owner`, in emission order, with line and column.
fn references_in<'a>(result: &'a ExtractionResult, owner: &str) -> Vec<(&'a str, u32, u32)> {
    let ids: Vec<&str> = result
        .nodes
        .iter()
        .filter(|n| n.name == owner)
        .map(|n| n.id.as_str())
        .collect();
    result
        .unresolved_references
        .iter()
        .filter(|r| {
            ids.contains(&r.from_node_id.as_str())
                && r.reference_kind == ReferenceKind::Edge(EdgeKind::References)
        })
        .map(|r| (r.reference_name.as_str(), r.line, r.column))
        .collect()
}

// Pinned (extractRustRouteMacro 7239-7275): identifier runs joined by `::` form one path, a `,` flushes it, and each
// reference sits at its first identifier (row + 1, column).
#[test]
fn recovery_u3_rust_routes_macro_references_each_handler_path_at_its_first_token() {
    let result = extract_checked(
        "src/main.rs",
        "fn rocket() { let r = routes![handlers::index, api::v1::get_user]; }",
        &rust_native(),
    );
    assert_eq!(
        references_in(&result, "rocket"),
        [("handlers::index", 1, 30), ("api::v1::get_user", 1, 47)]
    );
}

// Pinned (extractRustRouteMacro 7238, 7251 and 7262-7275): `catchers!` is read like `routes!`; only the macro's own
// token tree is walked, so a nested `[nested]` tree names nothing, and a trailing comma flushes no empty path.
#[test]
fn recovery_u3_rust_catchers_and_routes_read_only_the_top_token_tree() {
    let source = "fn mount() {\n    let c = catchers![not_found];\n    let n = routes![first, [nested], last::one,];\n}";
    let result = extract_checked("src/main.rs", source, &rust_native());
    assert_eq!(
        references_in(&result, "mount"),
        [("not_found", 2, 22), ("first", 3, 20), ("last::one", 3, 37)]
    );
}

// Pinned (extractRustRouteMacro 7236-7238): the macro name is the first named child's whole text, so `vec!` and a
// path-qualified `rocket::routes!` are not route macros and reference nothing.
#[test]
fn guard_recovery_u3_rust_other_and_qualified_macros_reference_nothing() {
    let source = "fn mount() {\n    let v = vec![a, b];\n    let s = rocket::routes![index];\n}";
    let result = extract_checked("src/main.rs", source, &rust_native());
    assert_eq!(references_in(&result, "mount"), Vec::<(&str, u32, u32)>::new());
}
