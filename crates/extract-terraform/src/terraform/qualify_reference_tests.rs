// codechi:test zit
use super::qualify_reference;
use super::test_support::*;

fn qualify(head: &str, attrs: &[&str]) -> Vec<String> {
    qualify_reference(head, &attrs.iter().map(|a| a.to_string()).collect::<Vec<_>>())
}

// fork __tests__/extraction.test.ts:13245
#[test]
fn var_x_inside_a_resource_is_referenced() {
    let code = "\nvariable \"region\" {}\nresource \"aws_s3_bucket\" \"b\" {\n  bucket = var.region\n}\n";
    assert!(ref_names(&run("main.tf", code)).contains(&"var.region"));
}

// fork __tests__/extraction.test.ts:13257
#[test]
fn a_module_output_chain_references_the_module() {
    let result = run("outputs.tf", "\noutput \"vpc_id\" {\n  value = module.vpc.vpc_id\n}\n");
    assert!(ref_names(&result).contains(&"module.vpc"));
}

// fork __tests__/extraction.test.ts:13268
#[test]
fn a_module_output_chain_also_references_the_scoped_output() {
    let result = run("outputs.tf", "\noutput \"vpc_id\" {\n  value = module.vpc.vpc_id\n}\n");
    assert!(ref_names(&result).contains(&"module.vpc:output.vpc_id"));
    let bare = run("main.tf", "output \"m\" {\n  value = module.vpc\n}\n");
    let bare_refs = ref_names(&bare);
    assert!(bare_refs.contains(&"module.vpc"));
    assert!(!bare_refs.iter().any(|r| r.contains(":output.")));
}

// fork __tests__/extraction.test.ts:13334
#[test]
fn a_module_outputs_chain_adds_a_remote_output_candidate() {
    let code = "\nresource \"aws_eks_cluster\" \"this\" {\n  vpc_id = module.vpc.outputs.vpc_id\n}\n";
    let refs = run("main.tf", code);
    let names = ref_names(&refs);
    assert!(names.contains(&"module.vpc"));
    assert!(names.contains(&"module.vpc:remote-output.vpc_id"));
    let plain = run("o.tf", "output \"x\" {\n  value = module.vpc.vpc_id\n}\n");
    assert!(!ref_names(&plain).iter().any(|r| r.contains(":remote-output.")));
}

// fork __tests__/extraction.test.ts:13449
#[test]
fn a_data_reference_drops_the_trailing_attribute() {
    let result = run("outputs.tf", "\noutput \"account\" {\n  value = data.aws_caller_identity.current.account_id\n}\n");
    assert!(ref_names(&result).contains(&"data.aws_caller_identity.current"));
}

// fork __tests__/extraction.test.ts:13460
#[test]
fn a_managed_resource_attribute_access_references_type_dot_name() {
    let result = run("main.tf", "\nresource \"aws_iam_policy\" \"p\" {\n  policy = aws_s3_bucket.my.arn\n}\n");
    assert!(ref_names(&result).contains(&"aws_s3_bucket.my"));
}

#[test]
fn heads_without_enough_segments_reference_nothing() {
    for (head, attrs) in [("var", &[][..]), ("local", &[]), ("module", &[]), ("data", &["t"]), ("upper", &[])] {
        assert!(qualify(head, attrs).is_empty(), "{head} {attrs:?}");
    }
}

#[test]
fn each_head_qualifies_to_its_declaration_address() {
    assert_eq!(qualify("var", &["x", "y"]), ["var.x"]);
    assert_eq!(qualify("local", &["k", "y"]), ["local.k"]);
    assert_eq!(qualify("data", &["t", "n", "a"]), ["data.t.n"]);
    assert_eq!(qualify("aws_x", &["y", "z"]), ["aws_x.y"]);
    assert_eq!(qualify("module", &["m"]), ["module.m"]);
}

#[test]
fn a_module_outputs_chain_gives_module_scoped_output_and_remote_output_in_that_order() {
    assert_eq!(
        qualify("module", &["m", "outputs", "x"]),
        ["module.m", "module.m:output.outputs", "module.m:remote-output.x"]
    );
    assert_eq!(qualify("module", &["m", "outputs"]), ["module.m", "module.m:output.outputs"]);
}
