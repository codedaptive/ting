// codechi:test rit
use super::extract_markup_file_with::extract_markup_file_with;
use ::extract_base::{ExtractCancel, KernelError};
use ::shared::{ExtractionResult, Language, NodeKind};

fn node_list(result: &ExtractionResult) -> Vec<(NodeKind, &str)> {
    result.nodes.iter().map(|n| (n.kind, n.name.as_str())).collect()
}

#[test]
fn set_token_cancels_erlang() {
    let cancel = ExtractCancel::new();
    cancel.set();
    assert_eq!(extract_markup_file_with("m.erl", "-module(m).\nf() -> ok.\n", Language::Erlang, &cancel), Err(KernelError::Cancelled));
}

#[test]
fn unset_token_preserves_erlang_result() {
    let result = extract_markup_file_with("m.erl", "-module(m).\nf() -> ok.\n", Language::Erlang, &ExtractCancel::new()).unwrap();
    assert_eq!(node_list(&result), [(NodeKind::File, "m.erl"), (NodeKind::Namespace, "m"), (NodeKind::Function, "f")]);
}

#[test]
fn unset_token_preserves_vue_result() {
    let source = "<template><div>Hello</div></template>\n";
    let result = extract_markup_file_with("App.vue", source, Language::Vue, &ExtractCancel::new()).unwrap();
    assert_eq!(node_list(&result), [(NodeKind::File, "App.vue"), (NodeKind::Component, "App")]);
}

#[test]
fn unset_token_returns_not_markup_for_unserved_language() {
    assert_eq!(extract_markup_file_with("a.x", "x", Language::Unknown, &ExtractCancel::new()), Err(KernelError::NotMarkup(Language::Unknown)));
}

mod integration {
    use super::{extract_markup_file_with, ExtractCancel, KernelError, Language, NodeKind};
    use ::shared::{EdgeKind, ReferenceKind};

    #[test]
    fn zit_objc_dispatch_extracts_class_and_method() {
        let source = "@interface Foo : NSObject\n@end\n@implementation Foo\n- (void)greet {}\n@end\n";
        let result = extract_markup_file_with("Foo.m", source, Language::Objc, &ExtractCancel::new()).unwrap();
        assert!(result.nodes.iter().any(|n| n.kind == NodeKind::Class && n.name == "Foo"));
        assert!(result.nodes.iter().any(|n| n.kind == NodeKind::Method && n.name == "greet" && n.qualified_name == "Foo::greet"));
    }

    #[test]
    fn zit_cfml_dispatch_extracts_tag_component_and_method() {
        let source = "<cfcomponent><cffunction name=\"save\"></cffunction></cfcomponent>";
        let result = extract_markup_file_with("Service.cfc", source, Language::Cfml, &ExtractCancel::new()).unwrap();
        assert!(result.nodes.iter().any(|n| n.kind == NodeKind::Class && n.name == "Service" && n.language == Language::Cfml));
        assert!(result.nodes.iter().any(|n| n.kind == NodeKind::Method && n.name == "save" && n.qualified_name == "Service::save"));
    }

    #[test]
    fn zit_cfscript_dispatch_extracts_script_component_and_method() {
        let source = "component { function save() {} }";
        let result = extract_markup_file_with("Service.cfs", source, Language::Cfscript, &ExtractCancel::new()).unwrap();
        assert!(result.nodes.iter().any(|n| n.kind == NodeKind::Class && n.name == "Service" && n.language == Language::Cfscript));
        assert!(result.nodes.iter().any(|n| n.kind == NodeKind::Method && n.name == "save" && n.qualified_name == "Service::save"));
    }

    #[test]
    fn zit_cfquery_dispatch_extracts_hash_expression_call() {
        let source = "SELECT * FROM t WHERE id = #getId()#";
        let result = extract_markup_file_with("query.sql", source, Language::Cfquery, &ExtractCancel::new()).unwrap();
        assert!(result.unresolved_references.iter().any(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls) && r.reference_name == "getId"));
    }

    #[test]
    fn zit_objc_dispatch_honours_cancellation() {
        let cancel = ExtractCancel::new();
        cancel.set();
        assert_eq!(extract_markup_file_with("Foo.m", "@implementation Foo\n@end", Language::Objc, &cancel), Err(KernelError::Cancelled));
    }

    #[test]
    fn zit_arkts_dispatch_honours_cancellation() {
        let cancel = ExtractCancel::new();
        cancel.set();
        let source = "@Entry\n@Component\nstruct Index {\n  build() {\n    Text('hello')\n  }\n}\n";
        assert_eq!(extract_markup_file_with("Index.ets", source, Language::Arkts, &cancel), Err(KernelError::Cancelled));
    }

    #[test]
    fn zit_arkts_dispatch_extracts_with_unset_cancellation() {
        let source = "@Entry\n@Component\nstruct Index {\n  build() {\n    Text('hello')\n  }\n}\n";
        let result = extract_markup_file_with("Index.ets", source, Language::Arkts, &ExtractCancel::new()).unwrap();
        assert!(result.nodes.iter().any(|n| n.kind == NodeKind::Struct && n.name == "Index"));
    }

    #[test]
    fn zit_cfquery_dispatch_honours_cancellation() {
        let cancel = ExtractCancel::new();
        cancel.set();
        assert_eq!(extract_markup_file_with("query.sql", "SELECT #getId()#", Language::Cfquery, &cancel), Err(KernelError::Cancelled));
    }

    #[test]
    fn zit_cfml_dispatch_ignores_cancellation() {
        let cancel = ExtractCancel::new();
        cancel.set();
        let result = extract_markup_file_with("Service.cfc", "<cfcomponent><cffunction name=\"save\"></cffunction></cfcomponent>", Language::Cfml, &cancel).unwrap();
        assert!(result.nodes.iter().any(|n| n.kind == NodeKind::Method && n.name == "save"));
    }

    #[test]
    fn zit_cfscript_dispatch_ignores_cancellation() {
        let cancel = ExtractCancel::new();
        cancel.set();
        let result = extract_markup_file_with("Service.cfs", "component { function save() {} }", Language::Cfscript, &cancel).unwrap();
        assert!(result.nodes.iter().any(|n| n.kind == NodeKind::Method && n.name == "save"));
    }
}
