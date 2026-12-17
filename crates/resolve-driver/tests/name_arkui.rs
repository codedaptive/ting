//! ArkUI attribute matching owns dotted ArkTS references and accepts only decorated functions.

use resolve_context_memory::context_of;
use resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use ::resolve_base_model::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use ::shared_model::{EdgeKind, Language, Node, NodeKind};
use resolve_context_memory::MemoryContext;
use resolve_base_resolver::JsImportResolver;
use resolve_driver::match_reference;

fn reference(name: &str, language: Language) -> UnresolvedRef {
    uref("caller", name, EdgeKind::Calls.into(), "call.ets", language, 7)
}

fn helper(id: &str, name: &str, file: &str, decorator: Option<&str>) -> Node {
    let mut n = node(id, NodeKind::Function, name, name, file, Language::Arkts, 1);
    n.decorators = decorator.map(|d| vec![d.into()]);
    n
}

fn answer(r: &UnresolvedRef, ctx: &MemoryContext) -> Option<ResolvedRef> {
    match_reference(
        r,
        ctx,
        &Default::default(),
        &Default::default(),
        &Default::default(),
        &Default::default(),
        &JsImportResolver::new(),
    )
}

fn expected(r: &UnresolvedRef, id: &str) -> Option<ResolvedRef> {
    Some(ResolvedRef::new(r, id, 0.85, ResolvedBy::ExactMatch))
}

#[test]
fn zut_each_arkui_decorator_binds_its_function() {
    for (written, name, decorator, id) in [
        (".fancyText", "fancyText", "Extend", "extend"),
        (".cardStyle", "cardStyle", "Styles", "styles"),
        (".animWidth", "animWidth", "AnimatableExtend", "animatable"),
        (".headerBuilder", "headerBuilder", "Builder", "builder"),
    ] {
        let r = reference(written, Language::Arkts);
        let ctx = context_of(vec![helper(id, name, "helpers.ets", Some(decorator))]);
        assert_eq!(answer(&r, &ctx), expected(&r, id), "{decorator}");
    }
}

#[test]
fn zut_unknown_attribute_is_owned_but_unresolved() {
    let r = reference(".width", Language::Arkts);
    // Ordinary qualified-name matching would accept this exact hit.
    let ctx = context_of(vec![helper("fallback", ".width", "call.ets", None)]);
    assert_eq!(answer(&r, &ctx), None);
}

#[test]
fn zut_undecorated_function_is_not_an_attribute_helper() {
    let r = reference(".plainHelper", Language::Arkts);
    let ctx = context_of(vec![helper("plain", "plainHelper", "helpers.ets", None)]);
    assert_eq!(answer(&r, &ctx), None);
}

#[test]
fn zut_unrelated_decorator_does_not_make_an_attribute_helper() {
    let r = reference(".plainHelper", Language::Arkts);
    let ctx = context_of(vec![helper("plain", "plainHelper", "helpers.ets", Some("Concurrent"))]);
    assert_eq!(answer(&r, &ctx), None);
}

#[test]
fn zut_decorated_function_wins_over_undecorated_namesake() {
    let r = reference(".cardStyle", Language::Arkts);
    let ctx = context_of(vec![
        helper("plain", "cardStyle", "call.ets", None),
        helper("decorated", "cardStyle", "helpers.ets", Some("Styles")),
    ]);
    assert_eq!(answer(&r, &ctx), expected(&r, "decorated"));
}

#[test]
fn zut_a_call_site_file_helper_does_not_break_a_two_way_tie() {
    let r = reference(".twinStyle", Language::Arkts);
    let ctx = context_of(vec![
        helper("other", "twinStyle", "other.ets", Some("Styles")),
        helper("local", "twinStyle", "call.ets", Some("Styles")),
    ]);
    assert_eq!(answer(&r, &ctx), None);
}

#[test]
fn zut_decorated_method_inside_struct_is_not_a_function() {
    let r = reference(".cardStyle", Language::Arkts);
    let mut method = helper("method", "cardStyle", "helpers.ets", Some("Builder"));
    method.kind = NodeKind::Method;
    method.qualified_name = "Card::cardStyle".into();
    let ctx = context_of(vec![method]);
    assert_eq!(answer(&r, &ctx), None);
}

#[test]
fn zut_decorated_typescript_function_is_not_an_arkts_helper() {
    let r = reference(".fancyText", Language::Arkts);
    let mut function = helper("foreign", "fancyText", "helpers.ts", Some("Extend"));
    function.language = Language::Typescript;
    let ctx = context_of(vec![function]);
    assert_eq!(answer(&r, &ctx), None);
}

#[test]
fn zut_arkts_reference_without_dot_is_not_owned() {
    let r = reference("fancyText", Language::Arkts);
    let ctx = context_of(vec![helper("extend", "fancyText", "helpers.ets", Some("Extend"))]);
    assert_eq!(answer(&r, &ctx), Some(ResolvedRef::new(&r, "extend", 0.9, ResolvedBy::ExactMatch)));
}

#[test]
fn zut_dotted_typescript_reference_is_not_owned() {
    let r = reference(".fancyText", Language::Typescript);
    let mut ordinary = helper("ordinary", ".fancyText", "helpers.ts", None);
    ordinary.language = Language::Typescript;
    let ctx = context_of(vec![helper("extend", "fancyText", "helpers.ets", Some("Extend")), ordinary]);
    assert_eq!(answer(&r, &ctx), Some(ResolvedRef::new(&r, "ordinary", 0.95, ResolvedBy::QualifiedName)));
}
