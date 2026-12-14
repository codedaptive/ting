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
    registry.register(Box::new(orphans::QueryTool {
        query: answer_references,
        project: ProjectTool {
            name: "references",
            definition: references_definition,
            answer: |p, args, _| orphans::answer(answer_references, p, args, None),
            worktree_notice: false,
        },
    }));
    registry.register(Box::new(orphans::QueryTool {
        query: answer_reachable,
        project: ProjectTool {
            name: "reachable",
            definition: reachable_definition,
            answer: |p, args, _| orphans::answer(answer_reachable, p, args, None),
            worktree_notice: false,
        },
    }));
    registry.register(Box::new(orphans::QueryTool {
        query: answer_orphaned_by,
        project: ProjectTool {
            name: "orphaned_by",
            definition: orphaned_by_definition,
            answer: |p, args, _| orphans::answer(answer_orphaned_by, p, args, None),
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
    registry.register(Box::new(orphans::QueryTool {
        query: answer_inline_check,
        project: ProjectTool {
            name: "inline_check",
            definition: inline_check_definition,
            answer: |p, args, _| orphans::answer(answer_inline_check, p, args, None),
            worktree_notice: false,
        },
    }));
}
