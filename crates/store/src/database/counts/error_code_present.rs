use persistence_kit::{escape_like_literal, Column, StoragePredicate};

pub(in crate::database) fn error_code_present(code: &str) -> StoragePredicate {
    let errors = Column::new("files", "errors");
    StoragePredicate::And(vec![
        StoragePredicate::IsNotNull(errors.clone()),
        StoragePredicate::LikePattern(
            errors,
            format!(r#"%"code":"{}"%"#, escape_like_literal(code, '!')),
            Some('!'),
        ),
    ])
}
