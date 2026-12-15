//! `tool_registry`: the tools the server serves.

mod refactor;
mod xiu;
use ::server_core_tools::protocol::ToolRegistry;
use ::tool_blast::handlers::blast::{blast_definition, handle_blast, BlastTool};
use ::tool_changed::handlers::xiu_changed::{changed_definition, handle_changed, ChangedTool};
use ::tool_nav_calls::callees::callees_definition;
use ::tool_nav_calls::callees::handle_callees;
use ::tool_nav_calls::callers::callers_definition;
use ::tool_nav_calls::callers::handle_callers;
use ::tool_explore_controller::explore_definition;
use ::tool_explore_controller::handle_explore;
use ::tool_nav_files::files::files_definition;
use ::tool_nav_files::files::handle_files;
use ::tool_grep_handler::{grep_definition, GrepTool};
use ::tool_grep_query::handle_grep;
use ::tool_nav_impact::impact::handle_impact;
use ::tool_nav_impact::impact::impact_definition;
use ::tool_node_handler::handle_node;
use ::tool_node_handler::node_definition;
use ::tool_node_handler::NodeTool;
pub mod orphans;
use tool_orphans_handler::{orphans_definition, OrphansTool};
use ::tool_orphans_inline_check::{answer_inline_check, inline_check_definition};
use ::tool_orphans_orphaned_by::{answer_orphaned_by, orphaned_by_definition};
use ::tool_orphans_reachable::{answer_reachable, reachable_definition};
use ::tool_orphans_references::{answer_references, references_definition};
use ::tool_parse_check::handlers::xiu_imports::{handle_imports, imports_definition, ImportsTool};
use ::tool_parse_check::handlers::xiu_module_path::{handle_module_path, module_path_definition, ModulePathTool};
use ::tool_parse_check::handlers::xiu_parse_check::ParseCheckTool;
use ::tool_nav_search::search::handle_search;
use ::tool_nav_search::search::search_definition;
use ::tool_status::handlers::status::handle_status;
use ::tool_status::handlers::status::status_definition;
use ::tool_suspects_handler::handlers::suspects::handle_suspects;
use ::tool_suspects_handler::handlers::suspects::suspects_definition;
use ::tool_suspects_handler::handlers::suspects::SuspectsTool;
use ::tool_symbol::handlers::xiu_symbol::{
    handle_symbol, handle_symbols_in, symbol_definition, symbols_in_definition, SymbolTool, SymbolsInTool,
};
use ::tool_explore_registry::explore_tool::ExploreTool;
use ::tool_support_registry::project_answer::ProjectAnswer;
use ::tool_support_registry::project_tool::ProjectTool;

/// Tools in fork listing order, including `GrepTool` after files, then blast and orphans, which the fork registers
/// as extensions after the core tools, then suspects: the fork loads extension folders by name, so `resolution`'s
/// suspects follows `queries`' grep, blast and orphans. Explore adds trusted capability text.
/// `GrepTool` selects the fork's nearest index after shared project admission; the table uses
/// `tool_support_project::open_indexed_project`. Xiu's tools follow suspects, in this order:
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
            answer: orphans::handle_orphans,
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
    xiu::register(&mut registry);
    refactor::register(&mut registry);
    commands::register(&mut registry);
    registry
}

mod commands;
mod status;
