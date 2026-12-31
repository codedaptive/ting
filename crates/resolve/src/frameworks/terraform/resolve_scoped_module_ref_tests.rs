// codechi:test zut
mod integration {
    use super::super::test_fixture::{answer, fixture, report};
    use ::shared::{EdgeKind, NodeKind};

    #[test]
    fn zit_terraform_module_scoped_reference_crosses_into_its_source() {
        let ctx = fixture(NodeKind::Namespace);
        let rows = [
            ("root entry", "examples/complete/main.tf", "module.vpc:file", EdgeKind::Imports, Some("root-file")),
            ("endpoints entry", "examples/complete/main.tf", "module.vpc_endpoints:file", EdgeKind::Imports, Some("endpoints-file")),
            ("endpoints input", "examples/complete/main.tf", "module.vpc_endpoints:var.vpc_id", EdgeKind::References, Some("endpoints-vpc-id")),
            ("root output", "examples/complete/outputs.tf", "module.vpc:output.vpc_id", EdgeKind::References, Some("root-output")),
            ("registry source", "examples/complete/main.tf", "module.rds_security_group:var.vpc_id", EdgeKind::References, None),
            ("missing module", "examples/complete/main.tf", "module.missing:var.x", EdgeKind::References, None),
        ];
        report(rows.into_iter().map(|(label, path, name, kind, expected)| {
            (label, answer(&ctx, path, name, kind), expected)
        }).collect());
    }
}
