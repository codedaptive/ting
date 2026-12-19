use super::ReachFn;

pub(crate) fn pass_reach(name: &str) -> Option<ReachFn> {
    Some(match name {
        "goImplements" => super::go_implements::go_implements_reach,
        "ifaceEdges" => super::interface::interface_reach,
        "mybatisEdges" => super::mybatis::mybatis_reach,
        "jsxEdges" => super::jsx::jsx_reach,
        "constAliasEdges" => super::const_alias::const_alias_reach,
        "testRequestEdges" => super::test_request::test_request_reach,
        "pascalEdges" => super::pascal_form::pascal_form_reach,
        "svelteKitEdges" => super::sveltekit::sveltekit_load_reach,
        "svelteKitLinkEdges" => super::sveltekit::sveltekit_link_reach,
        _ => return None,
    })
}
