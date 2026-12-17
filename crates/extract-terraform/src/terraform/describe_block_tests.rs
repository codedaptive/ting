// codechi:test zit
use super::describe_block;
use super::test_support::*;
use ::shared::Language;
use ::shared::NodeKind;

fn labels(values: &[&str]) -> Vec<String> {
    values.iter().map(|v| v.to_string()).collect()
}

// fork __tests__/extraction.test.ts:13122
#[test]
fn a_resource_block_is_a_class_named_and_qualified_type_dot_name() {
    let result = run("main.tf", "\nresource \"aws_s3_bucket\" \"my_bucket\" {\n  bucket = \"example\"\n}\n");
    let res = result.nodes.iter().find(|n| n.name == "aws_s3_bucket.my_bucket").expect("resource node");
    assert_eq!(res.kind, NodeKind::Class);
    assert_eq!(res.qualified_name, "aws_s3_bucket.my_bucket");
    assert_eq!(res.signature.as_deref(), Some("resource \"aws_s3_bucket\" \"my_bucket\""));
    assert_eq!(res.language, Language::Terraform);
}

// fork __tests__/extraction.test.ts:13137
#[test]
fn a_data_block_is_a_class_under_the_data_qualified_name() {
    let result = run("main.tf", "\ndata \"aws_caller_identity\" \"current\" {}\n");
    assert_eq!(qualified(&result, "data.aws_caller_identity.current").kind, NodeKind::Class);
}

// fork __tests__/extraction.test.ts:13147
#[test]
fn a_variable_block_is_a_variable_qualified_var_dot_name() {
    let code = "\nvariable \"region\" {\n  type    = string\n  default = \"us-east-1\"\n}\n";
    let result = run("variables.tf", code);
    let v = qualified(&result, "var.region");
    assert_eq!(v.kind, NodeKind::Variable);
    assert_eq!(v.name, "region");
}

// fork __tests__/extraction.test.ts:13161
#[test]
fn an_output_block_is_a_variable_qualified_output_dot_name() {
    let result = run("outputs.tf", "\noutput \"bucket_arn\" {\n  value = aws_s3_bucket.my_bucket.arn\n}\n");
    assert_eq!(qualified(&result, "output.bucket_arn").kind, NodeKind::Variable);
}

// fork __tests__/extraction.test.ts:13173
#[test]
fn a_module_block_is_a_module_qualified_module_dot_name() {
    let code = "\nmodule \"vpc\" {\n  source = \"./modules/vpc\"\n  cidr   = var.vpc_cidr\n}\n";
    let result = run("main.tf", code);
    assert_eq!(qualified(&result, "module.vpc").kind, NodeKind::Module);
}

// fork __tests__/extraction.test.ts:13186
#[test]
fn a_provider_block_is_a_namespace() {
    let result = run("main.tf", "\nprovider \"aws\" {\n  region = \"us-east-1\"\n}\n");
    assert_eq!(qualified(&result, "provider.aws").kind, NodeKind::Namespace);
}

#[test]
fn each_declaring_block_type_has_its_kind_name_qualified_name_and_signature() {
    let cases = [
        ("data", labels(&["t", "n"]), NodeKind::Class, "t.n", "data.t.n", "data \"t\" \"n\""),
        ("module", labels(&["m"]), NodeKind::Module, "m", "module.m", "module \"m\""),
        ("variable", labels(&["v"]), NodeKind::Variable, "v", "var.v", "variable \"v\""),
        ("output", labels(&["o"]), NodeKind::Variable, "o", "output.o", "output \"o\""),
        ("provider", labels(&["p"]), NodeKind::Namespace, "p", "provider.p", "provider \"p\""),
    ];
    for (block_type, block_labels, kind, name, qualified_name, signature) in cases {
        let decl = describe_block(block_type, &block_labels).expect(block_type);
        assert_eq!(decl.kind, kind, "{block_type}");
        assert_eq!(decl.name, name, "{block_type}");
        assert_eq!(decl.qualified_name, qualified_name, "{block_type}");
        assert_eq!(decl.signature, signature, "{block_type}");
    }
}

#[test]
fn missing_or_empty_labels_and_unknown_types_declare_nothing() {
    assert!(describe_block("resource", &labels(&["only_type"])).is_none());
    assert!(describe_block("resource", &labels(&["", "n"])).is_none());
    assert!(describe_block("data", &labels(&["t", ""])).is_none());
    assert!(describe_block("module", &labels(&[])).is_none());
    assert!(describe_block("variable", &labels(&[""])).is_none());
    assert!(describe_block("dynamic", &labels(&["rule"])).is_none());
}
