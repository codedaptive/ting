use persistence_kit::{ColumnDeclaration as Col, TableDeclaration};

pub(super) fn registry_jobs_table() -> TableDeclaration {
    TableDeclaration::new(
        "registry_jobs",
        vec![
            Col::int("job_id"),
            Col::text("repository").nullable(),
            Col::text("branch").nullable(),
            Col::text("commit_id").nullable(),
            Col::text("folder").nullable(),
            Col::text("index_folder").nullable(),
            Col::text("chain").nullable(),
        ],
        vec!["job_id".into()],
    )
}
