use persistence_kit::{ColumnDeclaration as Col, TableDeclaration};

pub(super) fn registry_job_needs_table() -> TableDeclaration {
    TableDeclaration::new(
        "registry_job_needs",
        vec![
            Col::int("job_id"),
            Col::text("identity"),
        ],
        vec!["job_id".into(), "identity".into()],
    )
}
