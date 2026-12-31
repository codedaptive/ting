// codechi:test rit
//! ArkUI attribute matching owns dotted ArkTS references and accepts only decorated functions.

use super::match_arkui_attribute::match_arkui_attribute;
use ::resolve_base::test_support::{context_of, node, uref};
use ::resolve_base::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use ::shared::{EdgeKind, Language, Node, NodeKind};

fn reference(name: &str, language: Language) -> UnresolvedRef {
    uref("caller", name, EdgeKind::Calls.into(), "call.ets", language, 7)
}

fn helper(id: &str, name: &str, file: &str, decorator: Option<&str>) -> Node {
    let mut n = node(id, NodeKind::Function, name, name, file, Language::Arkts, 1);
    n.decorators = decorator.map(|d| vec![d.into()]);
    n
}

fn expected(r: &UnresolvedRef, id: &str) -> Option<Option<ResolvedRef>> {
    Some(Some(ResolvedRef {
        original: r.clone(),
        target_node_id: id.into(),
        confidence: 0.85,
        resolved_by: ResolvedBy::ExactMatch,
        edge_kind: None,
        metadata: None,
        by_name: false,
        also_targets: vec![],
    }))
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
        assert_eq!(match_arkui_attribute(&r, &ctx), expected(&r, id), "{decorator}");
    }
}

#[test]
fn zut_unknown_attribute_is_owned_but_unresolved() {
    let r = reference(".width", Language::Arkts);
    assert_eq!(match_arkui_attribute(&r, &context_of(vec![])), Some(None));
}

#[test]
fn zut_undecorated_function_is_not_an_attribute_helper() {
    let r = reference(".plainHelper", Language::Arkts);
    let ctx = context_of(vec![helper("plain", "plainHelper", "helpers.ets", None)]);
    assert_eq!(match_arkui_attribute(&r, &ctx), Some(None));
}

#[test]
fn zut_unrelated_decorator_does_not_make_an_attribute_helper() {
    let r = reference(".plainHelper", Language::Arkts);
    let ctx = context_of(vec![helper("plain", "plainHelper", "helpers.ets", Some("Concurrent"))]);
    assert_eq!(match_arkui_attribute(&r, &ctx), Some(None));
}

#[test]
fn zut_decorated_function_wins_over_undecorated_namesake() {
    let r = reference(".cardStyle", Language::Arkts);
    let ctx = context_of(vec![
        helper("plain", "cardStyle", "call.ets", None),
        helper("decorated", "cardStyle", "helpers.ets", Some("Styles")),
    ]);
    assert_eq!(match_arkui_attribute(&r, &ctx), expected(&r, "decorated"));
}

#[test]
fn zut_a_call_site_file_helper_does_not_break_a_two_way_tie() {
    let r = reference(".twinStyle", Language::Arkts);
    let ctx = context_of(vec![
        helper("other", "twinStyle", "other.ets", Some("Styles")),
        helper("local", "twinStyle", "call.ets", Some("Styles")),
    ]);
    assert_eq!(match_arkui_attribute(&r, &ctx), Some(None));
}

#[test]
fn zut_decorated_method_inside_struct_is_not_a_function() {
    let r = reference(".cardStyle", Language::Arkts);
    let mut method = helper("method", "cardStyle", "helpers.ets", Some("Builder"));
    method.kind = NodeKind::Method;
    method.qualified_name = "Card::cardStyle".into();
    let ctx = context_of(vec![method]);
    assert_eq!(match_arkui_attribute(&r, &ctx), Some(None));
}

#[test]
fn zut_decorated_typescript_function_is_not_an_arkts_helper() {
    let r = reference(".fancyText", Language::Arkts);
    let mut function = helper("foreign", "fancyText", "helpers.ts", Some("Extend"));
    function.language = Language::Typescript;
    let ctx = context_of(vec![function]);
    assert_eq!(match_arkui_attribute(&r, &ctx), Some(None));
}

#[test]
fn zut_arkts_reference_without_dot_is_not_owned() {
    let r = reference("fancyText", Language::Arkts);
    let ctx = context_of(vec![helper("extend", "fancyText", "helpers.ets", Some("Extend"))]);
    assert_eq!(match_arkui_attribute(&r, &ctx), None);
}

#[test]
fn zut_dotted_typescript_reference_is_not_owned() {
    let r = reference(".fancyText", Language::Typescript);
    let ctx = context_of(vec![helper("extend", "fancyText", "helpers.ets", Some("Extend"))]);
    assert_eq!(match_arkui_attribute(&r, &ctx), None);
}
