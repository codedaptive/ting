use tool_grep_index::result::{GrepGroup, GrepHit, GrepResult, GrepSymbolRef};

/// Port of grep-command.ts's `JSON.stringify(result, null, 2)` output, with no newline.
/// Write strings directly: serde cannot retain a raw lone-surrogate escape inside a string.
pub fn grep_result_json(result: &GrepResult) -> String {
    let mut json = format!(
        "{{\n  \"pattern\": {},\n  \"filesSearched\": {},\n  \"totalHits\": {},\n  \"groups\": {},\n  \"truncated\": {{\n    \"files\": {},\n    \"hits\": {}\n  }}",
        quote_json(&result.pattern),
        result.files_searched,
        result.total_hits,
        array_json(result.groups.iter().map(group_json).collect(), "  "),
        result.truncated.files,
        result.truncated.hits,
    );
    if let Some(saved) = &result.saved {
        json.push_str(&format!(
            ",\n  \"saved\": {{\n    \"files\": {},\n    \"baselineChars\": {}\n  }}",
            saved.files, saved.baseline_chars
        ));
    }
    if result.strict {
        json.push_str(",\n  \"strict\": true");
    }
    json.push_str("\n}");
    json
}

fn group_json(group: &GrepGroup) -> String {
    let mut json = format!(
        "    {{\n      \"symbol\": {},\n      \"path\": {},\n      \"inDegree\": {},\n      \"hits\": {}",
        group.symbol.as_ref().map_or_else(|| "null".into(), symbol_json),
        quote_json(&group.path),
        group.in_degree,
        array_json(group.hits.iter().map(hit_json).collect(), "      "),
    );
    if let Some(questionable) = group.questionable_in_degree {
        json.push_str(&format!(
            ",\n      \"questionableInDegree\": {questionable}"
        ));
    }
    if group.stale {
        json.push_str(",\n      \"stale\": true");
    }
    json.push_str("\n    }");
    json
}

fn symbol_json(symbol: &GrepSymbolRef) -> String {
    format!(
        "{{\n        \"id\": {},\n        \"name\": {},\n        \"kind\": {},\n        \"path\": {},\n        \"span\": {}\n      }}",
        quote_json(&symbol.id),
        quote_json(&symbol.name),
        quote_json(&symbol.kind),
        quote_json(&symbol.path),
        quote_json(&symbol.span),
    )
}

fn hit_json(hit: &GrepHit) -> String {
    let mut text = quote_json(&hit.text);
    if let Some(unit) = hit.cut_surrogate {
        text.pop();
        text.push_str(&format!("\\u{unit:04x}\""));
    }
    format!(
        "        {{\n          \"line\": {},\n          \"text\": {text}\n        }}",
        hit.line
    )
}

fn array_json(items: Vec<String>, indent: &str) -> String {
    if items.is_empty() {
        return "[]".into();
    }
    format!("[\n{}\n{indent}]", items.join(",\n"))
}

// JSON.stringify uses short escapes for these controls, lowercase hex for the rest,
// and leaves all other Unicode scalars (including U+2028 and U+2029) raw.
fn quote_json(text: &str) -> String {
    let mut quoted = String::from("\"");
    for ch in text.chars() {
        match ch {
            '"' => quoted.push_str("\\\""),
            '\\' => quoted.push_str("\\\\"),
            '\u{8}' => quoted.push_str("\\b"),
            '\u{c}' => quoted.push_str("\\f"),
            '\n' => quoted.push_str("\\n"),
            '\r' => quoted.push_str("\\r"),
            '\t' => quoted.push_str("\\t"),
            '\u{0}'..='\u{1f}' => quoted.push_str(&format!("\\u{:04x}", u32::from(ch))),
            _ => quoted.push(ch),
        }
    }
    quoted.push('"');
    quoted
}
