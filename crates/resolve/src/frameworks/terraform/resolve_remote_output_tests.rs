// codechi:test rit
mod integration {
    use super::super::test_fixture::{answer, report};
    use ::resolve_base::test_support::{context_of, node};
    use ::shared::{EdgeKind, Language, NodeKind};

    #[test]
    fn zit_terraform_remote_output_reaches_one_component_output() {
        let rows = [
            ("literal component", "cloudposse/stack-config/yaml//modules/remote-state", "\"vpc\"", false, Some("vpc-output")),
            ("variable default", "cloudposse/stack-config/yaml//modules/remote-state", "var.vpc_component_name", false, Some("vpc-output")),
            ("ambiguous components", "cloudposse/stack-config/yaml//modules/remote-state", "\"vpc\"", true, None),
            ("not remote state", "cloudposse/stack-config/yaml//modules/other", "\"vpc\"", false, None),
        ];
        let mut results = Vec::new();
        for (label, source, component, ambiguous, expected) in rows {
            let lang = Language::Terraform;
            let mut ctx = context_of(vec![
                node("remote-module", NodeKind::Module, "vpc", "module.vpc", "components/eks/remote-state.tf", lang, 1),
                node("component-var", NodeKind::Variable, "vpc_component_name", "var.vpc_component_name", "components/eks/variables.tf", lang, 1),
                node("vpc-output", NodeKind::Variable, "vpc_id", "output.vpc_id", "components/vpc/outputs.tf", lang, 1),
            ]);
            ctx.add_file("components/eks/remote-state.tf", &format!("module \"vpc\" {{\n  source = \"{source}\"\n  component = {component}\n}}\n"));
            ctx.add_file("components/eks/variables.tf", "variable \"vpc_component_name\" {\n  default = \"vpc\"\n}\n");
            ctx.add_file("components/vpc/outputs.tf", "output \"vpc_id\" {}\n");
            if ambiguous {
                ctx.add_node(node("other-output", NodeKind::Variable, "vpc_id", "output.vpc_id", "other/vpc/outputs.tf", lang, 1));
                ctx.add_file("other/vpc/outputs.tf", "output \"vpc_id\" {}\n");
            }
            results.push((label, answer(&ctx, "components/eks/remote-state.tf", "module.vpc:remote-output.vpc_id", EdgeKind::References), expected));
        }
        report(results);
    }
}
