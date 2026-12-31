// codechi:test zut
mod integration {
    use super::super::test_fixture::{answer, fixture, report};
    use ::shared::{EdgeKind, NodeKind};

    #[test]
    fn zit_terraform_reference_resolves_in_its_module_directory() {
        let ctx = fixture(NodeKind::Namespace);
        let non_namespace = fixture(NodeKind::Class);
        let r = EdgeKind::References;
        let rows = [
            ("endpoints vpc_id", "modules/vpc-endpoints/main.tf", "var.vpc_id", Some("endpoints-vpc-id")),
            ("flow create", "modules/flow-log/main.tf", "var.create", Some("flow-create")),
            ("unrelated name", "examples/complete/main.tf", "var.name", None),
            ("same-directory local", "examples/complete/main.tf", "local.name", Some("example-local")),
            ("unrelated local", "main.tf", "local.name", None),
            ("root resource", "main.tf", "aws_vpc.this", Some("root-vpc")),
            ("tfvars ancestor", "envs/prod.tfvars", "var.name", Some("root-name")),
            ("non-tfvars ancestor", "envs/main.tf", "var.name", None),
            ("inherited provider", "modules/flow-log/main.tf", "provider.aws", Some("provider")),
        ];
        let mut results = Vec::new();
        for (label, path, name, expected) in rows {
            results.push((label, answer(&ctx, path, name, r), expected));
        }
        results.push(("provider non-namespace", answer(&non_namespace, "modules/flow-log/main.tf", "provider.aws", r), None));
        report(results);
    }
}
