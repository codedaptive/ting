use crate::done::xiu::XiuOwner::{self, *};

fn zut_xiu_owner_display() {
    let rows: [(XiuOwner, &str); 17] = [
        (References, "tools, crates/tool-orphans/src/handlers/references/read_references.rs:42"),
        (Reachable, "tools, crates/tool-orphans/src/handlers/reachable/reachable_json.rs:30"),
        (ModulePath, "tools, crates/tool-parse-check/src/handlers/xiu_module_path/module_path_json.rs:15"),
        (Imports, "tools, crates/tool-parse-check/src/handlers/xiu_imports/imports_json.rs:33"),
        (InlineCheck, "tools, crates/tool-orphans/src/handlers/inline_check/facts_answer.rs:61"),
        (OrphanedBy, "tools, crates/tool-orphans/src/handlers/orphaned_by/orphaned_by_read.rs:49"),
        (Symbol, "tools, crates/tool-symbol/src/handlers/xiu_symbol/answer_symbol.rs:35"),
        (
            Span,
            "tools, crates/tool-support/src/handlers/xiu/byte_range.rs:9 (byte_range), called from \
             crates/tool-support/src/handlers/xiu/symbol_answer_of.rs:18",
        ),
        (SymbolsIn, "tools, crates/tool-symbol/src/handlers/xiu_symbol/answer_symbols_in.rs:24"),
        (Changed, "tools, crates/tool-changed/src/handlers/xiu_changed/answer_changed.rs:27"),
        (
            Reread,
            "tools, crates/tool-changed/src/handlers/xiu_changed/answer_changed.rs:27; sync, the builder's re-read: \
             crates/builder-process/src/builder_process/builder_client_sync_paths.rs:9 (BuilderClient::sync_paths)",
        ),
        (Registry, "registry crates/cli/src/registry/tool_registry.rs:138-210 (orchestrator)"),
        (
            ParseCheck,
            "extract crates/extract/src/parse_check/parse_check.rs:22; tools \
             crates/tool-parse-check/src/handlers/xiu_parse_check/parse_check_tool_call.rs:19 (ParseCheckTool's \
             call); registry crates/cli/src/registry/tool_registry.rs:138-210 (orchestrator)",
        ),
        (
            Cli,
            "crates/cli: crates/cli/src/registry/tool_registry.rs:212-220 (CLI commands registered) and \
             crates/cli/src/run.rs:111 (dispatch_command answers `unknown command`)",
        ),
        (
            Writes,
            "tools, the read call the answer names (handlers registered at \
             crates/cli/src/registry/tool_registry.rs:138-210); sync if a builder write",
        ),
        (
            IndexWrites,
            "sync (crates/index/src/engine/sync_repo_tests.rs:183 rit_an_unchanged_tree_does_no_work; the first served \
             call on an unedited, current project)",
        ),
        (Nobody, ""),
    ];
    for (owner, want) in rows {
        assert_eq!(owner.to_string(), want, "{owner:?}");
    }
}

case_table! {
    zut_xiu_owner_display,
}
