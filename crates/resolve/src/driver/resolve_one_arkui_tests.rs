// codechi:test rit
//! ArkUI chained attributes resolve only to a unique decorated function.

use super::ReferenceResolver;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::test_support::{context_of, node, uref};
use ::resolve_base::types::{ResolvedBy, ResolvedRef};
use ::shared::{EdgeKind, Language, Node, NodeKind};

const STYLES: &str = "entry/src/main/ets/common/Styles.ets";
const INDEX: &str = "entry/src/main/ets/pages/Index.ets";

fn function(id: &str, name: &str, file: &str, line: u32, decorator: Option<&str>) -> Node {
    let mut result = node(id, NodeKind::Function, name, &format!("{file}::{name}"), file, Language::Arkts, line);
    result.decorators = decorator.map(|d| vec![d.into()]);
    result
}

fn project() -> MemoryContext {
    let mut exported = function("line_height", "lineHeight", STYLES, 31, None);
    exported.is_exported = Some(true);
    let mut index = node("index", NodeKind::Struct, "Index", "Index", INDEX, Language::Arkts, 6);
    index.end_line = 30;
    index.decorators = Some(vec!["Entry".into(), "Component".into()]);
    let mut build = node("build", NodeKind::Method, "build", "Index.build", INDEX, Language::Arkts, 11);
    build.end_line = 26;
    let mut ctx = context_of(vec![
        function("fancy", "fancyText", STYLES, 1, Some("Extend")),
        function("card", "cardStyle", STYLES, 7, Some("Styles")),
        function("anim", "animWidth", STYLES, 13, Some("AnimatableExtend")),
        function("header", "headerBuilder", STYLES, 18, Some("Builder")),
        function("twin_common", "twinStyle", STYLES, 23, Some("Styles")),
        function("plain", "plainHelper", STYLES, 28, None),
        exported,
        function("twin_local", "twinStyle", INDEX, 1, Some("Styles")),
        index,
        build,
    ]);
    ctx.add_file(STYLES, "export function lineHeight() {}\n");
    ctx.add_file(INDEX, "import { lineHeight } from '../common/Styles';\n");
    ctx
}

fn resolve(name: &str, line: u32, column: u32, imports: bool) -> Option<ResolvedRef> {
    let ctx = project();
    let imports_resolver = JsImportResolver::new();
    let resolver = ReferenceResolver::new(&ctx);
    let resolver = if imports { resolver.with_imports(&imports_resolver) } else { resolver };
    let mut r = uref("build", name, EdgeKind::Calls.into(), INDEX, Language::Arkts, line);
    r.column = column;
    resolver.resolve_one(&r)
}

fn answer(name: &str, line: u32, column: u32) -> Option<(String, f64, ResolvedBy)> {
    resolve(name, line, column, false).map(|r| (r.target_node_id, r.confidence, r.resolved_by))
}

#[test]
fn zut_extend_attribute_resolves() {
    assert_eq!(answer(".fancyText", 14, 9), Some(("fancy".into(), 0.85, ResolvedBy::ExactMatch)));
}

#[test]
fn zut_styles_attribute_resolves() {
    assert_eq!(answer(".cardStyle", 15, 9), Some(("card".into(), 0.85, ResolvedBy::ExactMatch)));
}

#[test]
fn zut_animatable_extend_attribute_resolves() {
    assert_eq!(answer(".animWidth", 16, 9), Some(("anim".into(), 0.85, ResolvedBy::ExactMatch)));
}

#[test]
fn zut_builder_attribute_resolves() {
    assert_eq!(answer(".headerBuilder", 24, 7), Some(("header".into(), 0.85, ResolvedBy::ExactMatch)));
}

#[test]
fn zut_unknown_attribute_is_unresolved() {
    assert_eq!(answer(".width", 17, 9), None);
}

#[test]
fn zut_undecorated_function_is_unresolved() {
    assert_eq!(answer(".plainHelper", 18, 9), None);
}

#[test]
fn zut_duplicate_decorated_functions_are_unresolved_even_with_one_local() {
    assert_eq!(answer(".twinStyle", 19, 9), None);
}

#[test]
fn zut_exported_undecorated_function_is_unresolved() {
    assert_eq!(answer(".lineHeight", 20, 9), None);
}

#[test]
fn zut_imported_undecorated_function_is_unresolved() {
    assert_eq!(resolve(".lineHeight", 20, 9, true), None);
}
