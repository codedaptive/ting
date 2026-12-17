//! `tool_registry`: the tools the server serves.

use ::server_core::protocol::ToolRegistry;
use ::tool_blast::handlers::blast::blast_definition;
use ::tool_blast::handlers::blast::handle_blast;
use ::tool_blast::handlers::blast::BlastTool;
use ::tool_changed::handlers::xiu_changed::{changed_definition, handle_changed, ChangedTool};
use ::tool_nav::handlers::callees::callees_definition;
use ::tool_nav::handlers::callees::handle_callees;
use ::tool_nav::handlers::callers::callers_definition;
use ::tool_nav::handlers::callers::handle_callers;
use ::tool_explore::handlers::explore::explore_definition;
use ::tool_explore::handlers::explore::handle_explore;
use ::tool_nav::handlers::files::files_definition;
use ::tool_nav::handlers::files::handle_files;
use ::tool_grep::handlers::grep::grep_definition;
use ::tool_grep::handlers::grep::handle_grep;
use ::tool_grep::handlers::grep::GrepTool;
use ::tool_nav::handlers::impact::handle_impact;
use ::tool_nav::handlers::impact::impact_definition;
use ::tool_node::handlers::node::handle_node;
use ::tool_node::handlers::node::node_definition;
use ::tool_node::handlers::node::NodeTool;
use ::tool_orphans::handlers::orphans::handle_orphans;
use ::tool_orphans::handlers::orphans::orphans_definition;
use ::tool_orphans::handlers::orphans::OrphansTool;
use ::tool_orphans::handlers::inline_check::{handle_inline_check, inline_check_definition, InlineCheckTool};
use ::tool_orphans::handlers::orphaned_by::{handle_orphaned_by, orphaned_by_definition, OrphanedByTool};
use ::tool_orphans::handlers::reachable::{handle_reachable, reachable_definition, ReachableTool};
use ::tool_orphans::handlers::references::{handle_references, references_definition, ReferencesTool};
use ::tool_parse_check::handlers::xiu_imports::{handle_imports, imports_definition, ImportsTool};
use ::tool_parse_check::handlers::xiu_module_path::{handle_module_path, module_path_definition, ModulePathTool};
use ::tool_parse_check::handlers::xiu_parse_check::ParseCheckTool;
use ::tool_nav::handlers::search::handle_search;
use ::tool_nav::handlers::search::search_definition;
use ::tool_status::handlers::status::handle_status;
use ::tool_status::handlers::status::status_definition;
use ::tool_suspects::handlers::suspects::handle_suspects;
use ::tool_suspects::handlers::suspects::suspects_definition;
use ::tool_suspects::handlers::suspects::SuspectsTool;
use ::tool_symbol::handlers::xiu_symbol::{
    handle_symbol, handle_symbols_in, symbol_definition, symbols_in_definition, SymbolTool, SymbolsInTool,
};

use ::tool_explore::registry::explore_tool::ExploreTool;
use ::tool_support::registry::project_answer::ProjectAnswer;
use ::tool_support::registry::project_tool::ProjectTool;

/// Tools in fork listing order, including `GrepTool` after files, then blast and orphans, which the fork registers
/// as extensions after the core tools, then suspects: the fork loads extension folders by name, so `resolution`'s
/// suspects follows `queries`' grep, blast and orphans. Explore adds trusted capability text.
/// `GrepTool` selects the fork's nearest index after shared project admission; the table uses
/// `tool_support::project::open_indexed_project`. Xiu's tools follow suspects, in this order:
/// `symbol`, `symbols_in`, `changed`, `parse_check`, `references`,
/// `reachable`, `orphaned_by`, `module_path`, `imports` and
/// `inline_check`; each answers JSON with no worktree notice, and parse-check reads no index rows.
/// The registry also holds what only the CLI's control connection reaches, never listed as tools:
/// the blast and orphans nested-repository gate (`ToolFormIndexGate`) and the commands the server answers for
/// `ccting/cliCommand` (server spec rule 39).
pub fn tool_registry() -> ToolRegistry {
    let mut registry = ToolRegistry::new();
    let read_tools: [(&'static str, fn() -> serde_json::Value, ProjectAnswer); 4] = [
        ("search", search_definition, handle_search),
        ("callers", callers_definition, handle_callers),
        ("callees", callees_definition, handle_callees),
        ("impact", impact_definition, handle_impact),
    ];
    for (name, definition, answer) in read_tools {
        registry.register(Box::new(ProjectTool {
            name,
            definition,
            answer,
            worktree_notice: true,
        }));
    }
    // In a session, node catches a stale file up before it reads (server spec rule 55).
    registry.register(Box::new(NodeTool {
        project: ProjectTool {
            name: "node",
            definition: node_definition,
            answer: handle_node,
            worktree_notice: true,
        },
    }));
    registry.register(Box::new(ExploreTool {
        project: ProjectTool {
            name: "explore",
            definition: explore_definition,
            answer: handle_explore,
            worktree_notice: true,
        },
    }));
    registry.register(Box::new(ProjectTool {
        name: "status",
        definition: status_definition,
        answer: handle_status,
        worktree_notice: false,
    }));
    registry.register(Box::new(ProjectTool {
        name: "files",
        definition: files_definition,
        answer: handle_files,
        worktree_notice: true,
    }));
    registry.register(Box::new(GrepTool {
        project: ProjectTool {
            name: "grep",
            definition: grep_definition,
            answer: handle_grep,
            worktree_notice: true,
        },
    }));
    registry.register(Box::new(BlastTool {
        project: ProjectTool {
            name: "blast",
            definition: blast_definition,
            answer: handle_blast,
            worktree_notice: true,
        },
    }));
    registry.register(Box::new(OrphansTool {
        project: ProjectTool {
            name: "orphans",
            definition: orphans_definition,
            answer: handle_orphans,
            worktree_notice: true,
        },
    }));
    registry.register(Box::new(SuspectsTool {
        project: ProjectTool {
            name: "suspects",
            definition: suspects_definition,
            answer: handle_suspects,
            worktree_notice: true,
        },
    }));
    // Xiu's tools answer JSON, so no worktree notice goes before their answers; parse-check opens no project.
    registry.register(Box::new(SymbolTool {
        project: ProjectTool {
            name: "symbol",
            definition: symbol_definition,
            answer: handle_symbol,
            worktree_notice: false,
        },
    }));
    registry.register(Box::new(SymbolsInTool {
        project: ProjectTool {
            name: "symbols_in",
            definition: symbols_in_definition,
            answer: handle_symbols_in,
            worktree_notice: false,
        },
    }));
    registry.register(Box::new(ChangedTool {
        project: ProjectTool {
            name: "changed",
            definition: changed_definition,
            answer: handle_changed,
            worktree_notice: false,
        },
    }));
    registry.register(Box::new(ParseCheckTool));
    registry.register(Box::new(ReferencesTool {
        project: ProjectTool {
            name: "references",
            definition: references_definition,
            answer: handle_references,
            worktree_notice: false,
        },
    }));
    registry.register(Box::new(ReachableTool {
        project: ProjectTool {
            name: "reachable",
            definition: reachable_definition,
            answer: handle_reachable,
            worktree_notice: false,
        },
    }));
    registry.register(Box::new(OrphanedByTool {
        project: ProjectTool {
            name: "orphaned_by",
            definition: orphaned_by_definition,
            answer: handle_orphaned_by,
            worktree_notice: false,
        },
    }));
    registry.register(Box::new(ModulePathTool {
        project: ProjectTool {
            name: "module_path",
            definition: module_path_definition,
            answer: handle_module_path,
            worktree_notice: false,
        },
    }));
    registry.register(Box::new(ImportsTool {
        project: ProjectTool {
            name: "imports",
            definition: imports_definition,
            answer: handle_imports,
            worktree_notice: false,
        },
    }));
    registry.register(Box::new(InlineCheckTool {
        project: ProjectTool {
            name: "inline_check",
            definition: inline_check_definition,
            answer: handle_inline_check,
            worktree_notice: false,
        },
    }));
    registry.set_cli_index_gate(Box::new(::cli_host::tool_forms::ToolFormIndexGate));
    for name in ["node", "files", "tests", "query", "callers", "callees", "impact", "implementations", "cycles"] {
        registry.register_cli_command(name, Box::new(::cli_nav::nav_commands::NavCliCommand));
    }
    registry.register_cli_command("checkpoint", Box::new(::cli_nav::checkpoint_command::CheckpointCliCommand));
    registry.register_cli_command("status", Box::new(::cli_index::StatusCliCommand));
    registry.register_cli_command("context", Box::new(::cli_nav::explore_commands::ContextCliCommand));
    registry.register_cli_command("affected", Box::new(::cli_nav::explore_commands::AffectedCliCommand));
    registry.register_cli_command("grep", Box::new(::cli_host::tool_forms::grep::GrepCliCommand));
    registry.register_cli_command("prompt-hook", Box::new(::cli_host::prompt_hook_command::PromptHookCliCommand::default()));
    registry
}
