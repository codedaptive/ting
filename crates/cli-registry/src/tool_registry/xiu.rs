use super::*;

pub(super) fn register(registry: &mut ToolRegistry) {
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
    registry.register(Box::new(ParseCheckTool(source_files::DiskSource)));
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
}
