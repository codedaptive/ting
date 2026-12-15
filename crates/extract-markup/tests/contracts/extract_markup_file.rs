use extract_markup::extract_markup_file;
use ::extract_base::KernelError;
use ::shared_model::FILE_LEVEL_LANGUAGES;
use ::extract_base_records::KERNEL_LANGUAGES;
use ::extract_base_records::TS_SIDE_LANGUAGES;
use ::shared_model::Language;
use ::shared_model::NodeKind;

/// The markup extractors, the CFML extractor and the native grammar-driven ArkTS, COBOL, Erlang, Nix, Objective-C,
/// Pascal, Solidity, Terraform, VB.NET and CFQuery extractors reached through this entry.
const HANDLED: [Language; 18] = [
    Language::Arkts,
    Language::Svelte,
    Language::Vue,
    Language::Astro,
    Language::Razor,
    Language::Liquid,
    Language::Xml,
    Language::Erlang,
    Language::Nix,
    Language::Pascal,
    Language::Solidity,
    Language::Terraform,
    Language::Cobol,
    Language::Vbnet,
    Language::Objc,
    Language::Cfml,
    Language::Cfscript,
    Language::Cfquery,
];

#[test]
fn the_languages_not_handled_here_are_not_markup() {
    let handled = |l: &Language| HANDLED.contains(l) || FILE_LEVEL_LANGUAGES.contains(l);
    let others = TS_SIDE_LANGUAGES.iter().filter(|l| !handled(l)).chain(KERNEL_LANGUAGES.iter()).copied();
    for language in others.chain([Language::Unknown]) {
        assert_eq!(extract_markup_file("a.x", "x", language), Err(KernelError::NotMarkup(language)));
    }
}

/// Fork __tests__/extraction.test.ts:331-361: Nix bindings produce functions and variables.
#[test]
fn nix_goes_through_the_generic_native_extractor() {
    let result = extract_markup_file("default.nix", "let simpleFn = arg: arg + 1; in { exportedValue = 10; }", Language::Nix);
    assert!(result.is_ok(), "Nix is refused instead of extracted: {result:?}");
    let result = result.unwrap_or_default();
    assert!(result.nodes.iter().any(|n| n.kind == NodeKind::Function && n.name == "simpleFn"));
    assert!(result.nodes.iter().any(|n| n.kind == NodeKind::Variable && n.name == "exportedValue"));
}

#[test]
fn pascal_forms_go_through_the_dfm_extractor_case_insensitively() {
    for path in ["Form.dfm", "Form.fmx", "Form.DFM", "Form.FmX"] {
        let result = extract_markup_file(path, "object Form1: TForm1\n  OnCreate = FormCreate\nend", Language::Pascal);
        assert!(result.is_ok(), "{path}: {result:?}");
        let result = result.unwrap();
        assert_eq!(result.nodes.iter().map(|node| node.kind).collect::<Vec<_>>(), [NodeKind::File, NodeKind::Component]);
        assert_eq!(result.nodes[1].qualified_name, format!("{path}#Form1"));
        assert_eq!(result.unresolved_references[0].reference_name, "FormCreate");
    }
}

#[test]
fn pascal_source_goes_through_the_native_walker() {
    let result = extract_markup_file("MyUnit.pas", "unit MyUnit;\ninterface\nimplementation\nend.", Language::Pascal);
    assert!(result.is_ok(), "Pascal is refused instead of extracted: {result:?}");
    let result = result.unwrap();
    assert!(result.nodes.iter().any(|node| node.kind == NodeKind::File && node.qualified_name == "MyUnit.pas"));
}

#[test]
fn erlang_goes_through_the_generic_native_extractor() {
    // The fork's `extractFromSource` (languages/erlang.ts) gives an Erlang module a file node, its module namespace,
    // and each function named with its arity: `my_server::start/0`, as `__tests__/extraction.test.ts` pins (#1610).
    let source = "-module(my_server).\n-export([start/0]).\n\nstart() -> ok.\nhelper() -> ok.\n";
    let result = extract_markup_file("src/my_server.erl", source, Language::Erlang);
    assert!(result.is_ok(), "Erlang is refused instead of extracted: {result:?}");
    let result = result.unwrap_or_default();
    let kinds: Vec<NodeKind> = result.nodes.iter().map(|n| n.kind).collect();
    assert!(kinds.contains(&NodeKind::Namespace), "{kinds:?}");
    let start = result.nodes.iter().find(|n| n.kind == NodeKind::Function && n.name == "start");
    assert_eq!(start.map(|n| n.qualified_name.as_str()), Some("my_server::start/0"));
}

#[test]
fn terraform_goes_through_the_generic_native_extractor() {
    // fork __tests__/extraction.test.ts:13115: Terraform is supported, so a resource block gives a file node and a
    // class named and qualified by its address (languages/terraform.ts).
    let source = "resource \"aws_s3_bucket\" \"b\" {\n  bucket = \"x\"\n}\n";
    let result = extract_markup_file("main.tf", source, Language::Terraform);
    assert!(result.is_ok(), "Terraform is refused instead of extracted: {result:?}");
    let result = result.unwrap_or_default();
    let kinds: Vec<NodeKind> = result.nodes.iter().map(|n| n.kind).collect();
    assert_eq!(kinds, [NodeKind::File, NodeKind::Class]);
    let class = &result.nodes[1];
    assert_eq!((class.name.as_str(), class.qualified_name.as_str()), ("aws_s3_bucket.b", "aws_s3_bucket.b"));
}
