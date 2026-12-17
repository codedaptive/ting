//! `is_sealed_module`: whether a JS/TS candidate's file is an ES module that exports nothing.

use std::sync::PoisonError;

use crate::has_esm_export::has_cjs_export;
use crate::has_esm_export::has_esm_export;
use crate::has_esm_export::has_import_statement;
use crate::is_esm_family::is_esm_family;
use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;
use shared_model::Node;
use ::strip_comments_strings::blank_string_contents;
use ::strip_comments_languages::{strip_comments_for_regex, CommentLang};

/// Whether `n` is in an ESM-family file that is a module exporting nothing (fork `isSealedModule`,
/// `name-matcher.ts:1961-2015`): no node of the file is exported, the source holds an `import` statement in code, and
/// it has no ESM export, `declare global` or CommonJS export. No other file can name anything in it. A classic script
/// (no `import`), a CommonJS file and an unreadable file are not sealed. The answer is kept per file in `memo`.
pub fn is_sealed_module(n: &Node, ctx: &dyn ResolutionContext, memo: &ExactNameMemo) -> bool {
    if !is_esm_family(n.language) {
        return false;
    }
    if let Some(&known) = memo.sealed_modules.lock().unwrap_or_else(PoisonError::into_inner).get(&n.file_path) {
        return known;
    }
    // Cheapest disqualifier first, as the fork does: nearly every module exports a node.
    let exports_node = ctx.shared_nodes_in_file(&n.file_path).iter().any(|f| f.is_exported == Some(true));
    let sealed = !exports_node
        && memo.file(ctx, &n.file_path).is_some_and(|file| {
            let source = &file.text;
            source.contains("import") && !has_cjs_export(source) && {
                let code = blank_string_contents(&strip_comments_for_regex(source, CommentLang::TypeScript), None);
                has_import_statement(&code) && !has_esm_export(&code)
            }
        });
    memo.sealed_modules.lock().unwrap_or_else(PoisonError::into_inner).insert(n.file_path.clone(), sealed);
    sealed
}
