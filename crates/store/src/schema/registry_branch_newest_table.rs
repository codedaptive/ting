use persistence_kit::{ColumnDeclaration as Col, TableDeclaration};

pub(super) fn registry_branch_newest_table() -> TableDeclaration {
    TableDeclaration::new(
        "registry_branch_newest",
        vec![
            Col::text("repository"),
            Col::text("branch"),
            Col::int("has_parent"),
            Col::text("parent"),
            Col::text("scope_digest"),
            Col::text("identity"),
        ],
        vec!["repository".into(), "branch".into(), "has_parent".into(), "parent".into(), "scope_digest".into()],
    )
}
