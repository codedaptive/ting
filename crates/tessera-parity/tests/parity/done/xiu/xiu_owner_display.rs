//! A Done 11 owner as the report's Owner column shows it: the lane and the code's file:line.
use std::fmt;

use super::XiuOwner;

impl fmt::Display for XiuOwner {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            XiuOwner::Symbol => "tools, crates/tool-symbol/src/handlers/xiu_symbol/answer_symbol.rs:35",
            XiuOwner::Span => {
                "tools, crates/tool-support/src/handlers/xiu/byte_range.rs:9 (byte_range), called from \
                 crates/tool-support/src/handlers/xiu/symbol_answer_of.rs:18"
            }
            XiuOwner::SymbolsIn => "tools, crates/tool-symbol/src/handlers/xiu_symbol/answer_symbols_in.rs:24",
            XiuOwner::Changed => "tools, crates/tool-changed/src/handlers/xiu_changed/answer_changed.rs:27",
            XiuOwner::Reread => {
                "tools, crates/tool-changed/src/handlers/xiu_changed/answer_changed.rs:27; sync, the builder's \
                 re-read: crates/builder-process/src/builder_process/builder_client_sync_paths.rs:9 \
                 (BuilderClient::sync_paths)"
            }
            XiuOwner::Registry => "registry crates/cli/src/registry/tool_registry.rs:138-210 (orchestrator)",
            XiuOwner::OrphanedBy => "tools, crates/tool-orphans/src/handlers/orphaned_by/orphaned_by_read.rs:49",
            XiuOwner::References => "tools, crates/tool-orphans/src/handlers/references/read_references.rs:42",
            XiuOwner::Reachable => "tools, crates/tool-orphans/src/handlers/reachable/reachable_json.rs:30",
            XiuOwner::ModulePath => "tools, crates/tool-parse-check/src/handlers/xiu_module_path/module_path_json.rs:15",
            XiuOwner::Imports => "tools, crates/tool-parse-check/src/handlers/xiu_imports/imports_json.rs:33",
            XiuOwner::InlineCheck => "tools, crates/tool-orphans/src/handlers/inline_check/facts_answer.rs:61",
            XiuOwner::ParseCheck => {
                "extract crates/extract/src/parse_check/parse_check.rs:22; tools \
                 crates/tool-parse-check/src/handlers/xiu_parse_check/parse_check_tool_call.rs:19 (ParseCheckTool's \
                 call); registry crates/cli/src/registry/tool_registry.rs:138-210 (orchestrator)"
            }
            XiuOwner::Cli => {
                "crates/cli: crates/cli/src/registry/tool_registry.rs:212-220 (CLI commands registered) and \
                 crates/cli/src/run.rs:111 (dispatch_command answers `unknown command`)"
            }
            XiuOwner::Writes => {
                "tools, the read call the answer names (handlers registered at \
                 crates/cli/src/registry/tool_registry.rs:138-210); sync if a builder write"
            }
            XiuOwner::IndexWrites => {
                "sync (crates/index/src/engine/sync_repo_tests.rs:183 rit_an_unchanged_tree_does_no_work; the first \
                 served call on an unedited, current project)"
            }
            XiuOwner::Nobody => "",
        })
    }
}
