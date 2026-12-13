use crate::mcp_text_entries::mcp_text_entries;
use serde_json::json;

fn mcp_text_list_item() {
    assert_eq!(
        mcp_text_entries("- segmentsByTokenizing (method) - Sources/Splash/Tokenizing/Tokenizer.swift:10\n"),
        vec![json!({"name": "segmentsByTokenizing", "kind": "method", "filePath": "Sources/Splash/Tokenizing/Tokenizer.swift", "line": "10"})]
    );
}

fn mcp_text_list_expands_multiple_lines() {
    assert_eq!(
        mcp_text_entries("- from_str (method) - src/parse.rs:34, 38, 42\n"),
        vec![
            json!({"name": "from_str", "kind": "method", "filePath": "src/parse.rs", "line": "34"}),
            json!({"name": "from_str", "kind": "method", "filePath": "src/parse.rs", "line": "38"}),
            json!({"name": "from_str", "kind": "method", "filePath": "src/parse.rs", "line": "42"}),
        ]
    );
}

fn mcp_text_list_ignores_trailing_description() {
    assert_eq!(
        mcp_text_entries("- Error (struct) - src/parse.rs:21 — via reference\n"),
        vec![json!({"name": "Error", "kind": "struct", "filePath": "src/parse.rs", "line": "21"})]
    );
}

fn mcp_text_list_name_with_colons() {
    assert_eq!(
        mcp_text_entries("- executeUpdate:error:withArgumentsInArray:orDictionary:orVAList: (method) - src/fmdb/FMDatabase.m:999\n"),
        vec![json!({"name": "executeUpdate:error:withArgumentsInArray:orDictionary:orVAList:", "kind": "method", "filePath": "src/fmdb/FMDatabase.m", "line": "999"})]
    );
}

fn mcp_text_heading_with_search_location() {
    assert_eq!(
        mcp_text_entries("**FMResultSet** (class)\nsrc/fmdb/FMResultSet.h:37\n"),
        vec![json!({"name": "FMResultSet", "kind": "class", "filePath": "src/fmdb/FMResultSet.h", "line": "37"})]
    );
}

fn mcp_text_heading_with_node_location_after_blank() {
    assert_eq!(
        mcp_text_entries("**Grammar** (struct)\n\n**Location:** src/lib.rs:158\n"),
        vec![json!({"name": "Grammar", "kind": "struct", "filePath": "src/lib.rs", "line": "158"})]
    );
}

fn mcp_text_heading_without_location_does_not_consume_list_item() {
    assert_eq!(
        mcp_text_entries("**FMResultSet** (class)\n\n- beginTransaction:withBlock: (method) - src/fmdb/FMDatabase.m:100\n"),
        vec![json!({"name": "beginTransaction:withBlock:", "kind": "method", "filePath": "src/fmdb/FMDatabase.m", "line": "100"})]
    );
}

fn mcp_text_calls_trail_expands_lines_and_ignores_more() {
    assert_eq!(
        mcp_text_entries("**Calls →** Grammar (Sources/Splash/Grammar/Grammar.swift:12), comparator (src/parse.rs:293, 305, 322), +2 more\n"),
        vec![
            json!({"name": "Grammar", "filePath": "Sources/Splash/Grammar/Grammar.swift", "line": "12"}),
            json!({"name": "comparator", "filePath": "src/parse.rs", "line": "293"}),
            json!({"name": "comparator", "filePath": "src/parse.rs", "line": "305"}),
            json!({"name": "comparator", "filePath": "src/parse.rs", "line": "322"}),
        ]
    );
}

fn mcp_text_called_by_trail() {
    assert_eq!(
        mcp_text_entries("**Called by ←** Grammar (Sources/Splash/Grammar/Grammar.swift:12)\n"),
        vec![json!({"name": "Grammar", "filePath": "Sources/Splash/Grammar/Grammar.swift", "line": "12"})]
    );
}

fn mcp_text_file_symbols_with_and_without_signature() {
    assert_eq!(
        mcp_text_entries("**src/fmdb/FMDatabase.m** — 114 symbols, used by callers\n- `FMResultSet` (class) — :36\n- `identifier` (function) (input: &str, pos: Position) -> Result<(&str, &str), Error> — :220\n"),
        vec![
            json!({"name": "FMResultSet", "kind": "class", "filePath": "src/fmdb/FMDatabase.m", "line": "36"}),
            json!({"name": "identifier", "kind": "function", "filePath": "src/fmdb/FMDatabase.m", "line": "220"}),
        ]
    );
}

fn mcp_text_stops_at_first_stderr_or_exit_marker() {
    assert_eq!(
        mcp_text_entries("- Error (struct) - src/parse.rs:21\n--- stderr ---\n- Hidden (class) - src/hidden.rs:99\n--- exit 0 ---\n"),
        vec![json!({"name": "Error", "kind": "struct", "filePath": "src/parse.rs", "line": "21"})]
    );
}

case_table! {
    mcp_text_list_item,
    mcp_text_list_expands_multiple_lines,
    mcp_text_list_ignores_trailing_description,
    mcp_text_list_name_with_colons,
    mcp_text_heading_with_search_location,
    mcp_text_heading_with_node_location_after_blank,
    mcp_text_heading_without_location_does_not_consume_list_item,
    mcp_text_calls_trail_expands_lines_and_ignores_more,
    mcp_text_called_by_trail,
    mcp_text_file_symbols_with_and_without_signature,
    mcp_text_stops_at_first_stderr_or_exit_marker,
}
