use ::shared::FILE_LEVEL_LANGUAGES;
use persistence_kit::{Column, StoragePredicate, TypedValue};

use super::error_code_present::error_code_present;

pub(in crate::database) fn missing_symbols_predicate() -> StoragePredicate {
    let nodes = Column::new("files", "node_count");
    let file_level = StoragePredicate::In(
        Column::new("files", "language"),
        FILE_LEVEL_LANGUAGES.iter().map(|lang| TypedValue::Text(lang.as_str().into())).collect(),
    );
    StoragePredicate::Or(vec![
        error_code_present("parser_error"),
        StoragePredicate::And(vec![
            StoragePredicate::Eq(nodes.clone(), TypedValue::Int(0)),
            StoragePredicate::Not(Box::new(file_level)),
            StoragePredicate::Or(vec![
                StoragePredicate::Not(Box::new(errors_like("[{%"))),
                errors_like(r#"%"severity":"error"%"#),
                error_code_present("parse_error"),
            ]),
        ]),
        StoragePredicate::And(vec![
            StoragePredicate::Neq(nodes, TypedValue::Int(0)),
            error_code_present("parse_error"),
        ]),
    ])
}

fn errors_like(pattern: &str) -> StoragePredicate {
    let errors = Column::new("files", "errors");
    StoragePredicate::And(vec![
        StoragePredicate::IsNotNull(errors.clone()),
        StoragePredicate::LikePattern(errors, pattern.into(), None),
    ])
}
