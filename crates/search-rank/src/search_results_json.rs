//! Search hits as the CLI's JavaScript pretty JSON, including the database row's node shape.

use search_api::SearchResult;
use serde_json::Value;

use ::shared_text::js_number_string;

/// Render hits as `JSON.stringify(results, null, 2)`, without a trailing newline.
/// The row's key order, null visibility and concrete flags differ from `Node`'s serde shape;
/// numbers use JavaScript spelling to match the fork's CLI output.
pub fn search_results_json(results: &[SearchResult]) -> String {
    if results.is_empty() {
        return "[]".into();
    }
    format!(
        "[\n{}\n]",
        results
            .iter()
            .map(|result| {
                let node = &result.node;
                let mut fields = vec![
                    ("id", Value::String(node.id.clone()).to_string()),
                    ("kind", Value::from(node.kind.as_str()).to_string()),
                    ("name", Value::String(node.name.clone()).to_string()),
                    (
                        "qualifiedName",
                        Value::String(node.qualified_name.clone()).to_string(),
                    ),
                    (
                        "filePath",
                        Value::String(node.file_path.clone()).to_string(),
                    ),
                    ("language", Value::from(node.language.as_str()).to_string()),
                    ("startLine", js_number_string(f64::from(node.start_line))),
                    ("endLine", js_number_string(f64::from(node.end_line))),
                    (
                        "startColumn",
                        js_number_string(f64::from(node.start_column)),
                    ),
                    ("endColumn", js_number_string(f64::from(node.end_column))),
                ];
                for (key, value) in [
                    ("docstring", &node.docstring),
                    ("signature", &node.signature),
                ] {
                    if let Some(value) = value {
                        fields.push((key, Value::String(value.clone()).to_string()));
                    }
                }
                fields.push((
                    "visibility",
                    match node.visibility {
                        Some(value) => Value::from(value.as_str()).to_string(),
                        None => "null".into(),
                    },
                ));
                for (key, value) in [
                    ("isExported", node.is_exported),
                    ("isAsync", node.is_async),
                    ("isStatic", node.is_static),
                    ("isAbstract", node.is_abstract),
                ] {
                    fields.push((key, (value == Some(true)).to_string()));
                }
                for (key, values) in [
                    ("decorators", &node.decorators),
                    ("typeParameters", &node.type_parameters),
                ] {
                    if let Some(values) = values {
                        // Serde supplies JSON string escaping and empty arrays; shift its pretty
                        // array indentation to the node field's six-space nesting level.
                        fields.push((
                            key,
                            format!(
                                "{:#}",
                                Value::Array(values.iter().cloned().map(Value::String).collect())
                            )
                            .replace('\n', "\n      "),
                        ));
                    }
                }
                if let Some(value) = &node.return_type {
                    fields.push(("returnType", Value::String(value.clone()).to_string()));
                }
                // A database timestamp crosses the fork's JavaScript Number boundary first.
                fields.push(("updatedAt", js_number_string(node.updated_at as f64)));
                format!(
                    "  {{\n    \"node\": {{\n{}\n    }},\n    \"score\": {}\n  }}",
                    fields
                        .into_iter()
                        .map(|(key, value)| format!("      \"{key}\": {value}"))
                        .collect::<Vec<_>>()
                        .join(",\n"),
                    if result.score.is_finite() {
                        js_number_string(result.score)
                    } else {
                        "null".into()
                    }
                )
            })
            .collect::<Vec<_>>()
            .join(",\n")
    )
}
