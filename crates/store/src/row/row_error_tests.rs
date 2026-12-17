// codechi:test zit
//! `RowError` messages name the column.

use super::{RowError, SqlValue};

#[test]
fn each_error_names_its_column() {
    let errors = [
        RowError::MissingColumn { column: "id" },
        RowError::WrongType {
            column: "name",
            expected: "text",
            found: SqlValue::Null,
        },
        RowError::OutOfRange {
            column: "line",
            value: -1,
        },
        RowError::UnknownValue {
            column: "kind",
            value: "gizmo".into(),
        },
        RowError::Unsupported {
            column: "id".into(),
            found: "blob",
        },
        RowError::Unencodable {
            column: "errors",
            reason: "key must be a string".into(),
        },
    ];
    let messages: Vec<String> = errors.iter().map(ToString::to_string).collect();
    assert_eq!(
        messages,
        [
            "column id is missing from the row",
            "column name holds Null, expected text",
            "column line holds -1, out of range",
            "column kind holds unknown value \"gizmo\"",
            "column id holds a blob value, which no store column holds",
            "column errors cannot be encoded as JSON: key must be a string",
        ]
    );
}
