// codechi:test rit
//! Test-only CommonJS export names (recovery U3): a module-level function assigned to `exports.NAME`,
//! `module.exports.NAME` or `exports["NAME"]` is an exported function named by that property. Pin: f2b04c92
//! src/extraction/tree-sitter.ts extractFunction 2307-2338 and 2368, commonJsExportName 7343-7364 and
//! quotedIdentifier 713-716.

use super::native_fixture::Native;
use super::observe::extract_checked;
use ::shared::EdgeKind;
use ::shared::ExtractionResult;
use ::shared::Language;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

fn typescript_native() -> Native {
    Native {
        functions: &["function_declaration", "arrow_function", "function_expression"],
        ..Native::new("typescript", Language::Typescript)
    }
}

/// Every function's name and export flag, sorted by name.
fn functions(result: &ExtractionResult) -> Vec<(&str, Option<bool>)> {
    let mut found: Vec<(&str, Option<bool>)> = result
        .nodes
        .iter()
        .filter(|n| n.kind == NodeKind::Function)
        .map(|n| (n.name.as_str(), n.is_exported))
        .collect();
    found.sort();
    found
}

/// The `calls` refs from every node named `owner`; empty when no such node exists.
fn calls_of<'a>(result: &'a ExtractionResult, owner: &str) -> Vec<&'a str> {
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
                && r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls)
        })
        .map(|r| r.reference_name.as_str())
        .collect()
}

// Pinned (extractFunction 2325-2337 and 2368, commonJsExportName 7353-7363): a property of `exports` or
// `module.exports`, and a quoted identifier key of `exports[...]`, names the assigned function, which is exported and
// owns its calls.
#[test]
fn recovery_u3_typescript_commonjs_export_assignments_name_exported_functions() {
    let source = "exports.getItems = async (req) => { fetchAll(); };\nmodule.exports.list = function () { listAll(); };\nexports[\"remove\"] = () => { drop(); };\n";
    let result = extract_checked("src/routes.ts", source, &typescript_native());
    assert_eq!(
        functions(&result),
        [("getItems", Some(true)), ("list", Some(true)), ("remove", Some(true))]
    );
    assert_eq!(calls_of(&result, "getItems"), ["fetchAll"]);
    assert_eq!(calls_of(&result, "list"), ["listAll"]);
    assert_eq!(calls_of(&result, "remove"), ["drop"]);
}

// Pinned (commonJsExportName 7357-7362 and quotedIdentifier 713-716; visitFunctionBody 7662-7705 never asks it): a
// non-identifier quoted key, `module.exports` itself, another object's property and an export assignment inside a
// function body name nothing, so only `wrapper` is a function.
#[test]
fn guard_recovery_u3_typescript_non_export_assignments_stay_anonymous() {
    let source = "exports[\"not-ok\"] = () => { a(); };\nmodule.exports = function () { b(); };\nother.x = () => { c(); };\nfunction wrapper() { exports.inner = () => { d(); }; }\n";
    let result = extract_checked("src/routes.ts", source, &typescript_native());
    assert_eq!(functions(&result), [("wrapper", None)]);
}
