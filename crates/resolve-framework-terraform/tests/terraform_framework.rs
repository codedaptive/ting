use resolve_framework_api::FrameworkResolver;
use ::resolve_base_model::context::MemoryContext;
use ::resolve_base_model::test_support::uref;
use ::shared_model::{EdgeKind, Language};
use resolve_framework_terraform::TerraformFramework;

#[test]
fn terraform_framework_claims_owns_and_detects() {
    let ctx = MemoryContext::default();
    let at = |language| uref("caller", "var.x", EdgeKind::References.into(), "main.tf", language, 1);
    let detects = |files: &[&str]| {
        let mut ctx = MemoryContext::default();
        for f in files {
            ctx.add_file(f, "");
        }
        TerraformFramework.detect(&ctx).unwrap()
    };
    let rows = [
        ("claims module file", TerraformFramework.claims_reference("module.vpc:file"), true),
        ("claims module input", TerraformFramework.claims_reference("module.vpc:var.cidr"), true),
        ("claims module output", TerraformFramework.claims_reference("module.vpc:output.id"), true),
        ("claims remote output", TerraformFramework.claims_reference("module.vpc:remote-output.id"), true),
        ("no claim on a module", TerraformFramework.claims_reference("module.vpc"), false),
        ("no claim on a variable", TerraformFramework.claims_reference("var.x"), false),
        ("no claim on file with a tail", TerraformFramework.claims_reference("module.vpc:files"), false),
        ("owns a terraform ref", TerraformFramework.owns_reference(&at(Language::Terraform), &ctx), true),
        ("does not own a go ref", TerraformFramework.owns_reference(&at(Language::Go), &ctx), false),
        ("detects a tfvars file", detects(&["main.go", "envs/prod.tfvars"]), true),
        ("detects a tofu file", detects(&["main.tofu"]), true),
        ("no detect with only go", detects(&["main.go"]), false),
    ];
    let failures: Vec<_> = rows.iter().filter(|(_, got, want)| got != want).map(|(label, ..)| *label).collect();
    assert!(failures.is_empty(), "rows failed: {failures:?}");
}
