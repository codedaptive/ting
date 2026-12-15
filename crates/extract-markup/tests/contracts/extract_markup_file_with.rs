use extract_markup::extract_markup_file_with;
use extract_base_context::ExtractCancel;
use extract_base::KernelError;
use ::shared_model::{EdgeKind, ReferenceKind, Language, NodeKind};

#[test]
fn grammar_walkers_stop_on_cancellation() {
    let cancel = ExtractCancel::new();
    cancel.set();
    for (path, source, language) in [
        ("m.erl", "-module(m).\nf() -> ok.\n", Language::Erlang),
        ("Foo.m", "@implementation Foo\n@end", Language::Objc),
        ("Index.ets", "@Entry\n@Component\nstruct Index { build() { Text('hello') } }", Language::Arkts),
        ("query.sql", "SELECT #getId()#", Language::Cfquery),
        ("m.pas", "unit M; interface implementation end.", Language::Pascal),
        ("m.vb", "Module M\nEnd Module", Language::Vbnet),
        ("m.sol", "contract C {}", Language::Solidity),
        ("m.tf", "variable \"a\" {}", Language::Terraform),
        ("m.cbl", "PROGRAM-ID. A.", Language::Cobol),
        ("m.nix", "{ }", Language::Nix),
    ] {
        assert_eq!(extract_markup_file_with(path, source, language, &cancel), Err(KernelError::Cancelled), "{path}");
    }
}

#[test]
fn cfml_and_script_components_extract_even_when_cancelled() {
    let cancel = ExtractCancel::new();
    cancel.set();
    for (path, source, language) in [
        ("Service.cfc", "<cfcomponent><cffunction name=\"save\"></cffunction></cfcomponent>", Language::Cfml),
        ("Service.cfs", "component { function save() {} }", Language::Cfscript),
    ] {
        let result = extract_markup_file_with(path, source, language, &cancel).unwrap();
        assert!(result.nodes.iter().any(|n| n.kind == NodeKind::Class && n.name == "Service" && n.language == language));
        assert!(result.nodes.iter().any(|n| n.kind == NodeKind::Method && n.name == "save" && n.qualified_name == "Service::save"));
    }
}

#[test]
fn zit_objc_dispatch_extracts_class_and_method() {
    let source = "@interface Foo : NSObject\n@end\n@implementation Foo\n- (void)greet {}\n@end\n";
    let result = extract_markup_file_with("Foo.m", source, Language::Objc, &ExtractCancel::new()).unwrap();
    assert!(result.nodes.iter().any(|n| n.kind == NodeKind::Class && n.name == "Foo"));
    assert!(result.nodes.iter().any(|n| n.kind == NodeKind::Method && n.name == "greet" && n.qualified_name == "Foo::greet"));
}

#[test]
fn zit_cfquery_dispatch_extracts_hash_expression_call() {
    let source = "SELECT * FROM t WHERE id = #getId()#";
    let result = extract_markup_file_with("query.sql", source, Language::Cfquery, &ExtractCancel::new()).unwrap();
    assert!(result.unresolved_references.iter().any(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls) && r.reference_name == "getId"));
}
