//! `JsImportResolver::find_exported_symbol`: the declaration a module exports, through re-export chains.

use std::collections::HashSet;

use super::js_import_resolver::cache_key;
use resolve_base_exports::esm_default_export;
use resolve_base_exports::ExportWant;
use resolve_base_exports::exported_by_name;
use resolve_base_exports::exported_member;
use resolve_base_exports::has_esm_default_export;
use super::js_import_resolver::JsImportResolver;
use super::follow_re_exports::REEXPORT_MAX_DEPTH;
use resolve_base_exports::StatedDefault;
use resolve_base_exports::stated_default_export;
use resolve_base_exports::unstated_default_guess;
use resolve_base_model::context::ResolutionContext;
use resolve_base_paths_import::is_esm_language;
use ::shared_model::Language;
use ::shared_model::Node;

impl JsImportResolver {
    /// Finds the export `want` names in `file`, following `export { x } from './other'` and `export * from './other'`
    /// until the original declaration; when nothing the file declares or forwards is the name, a member of something the
    /// file exports (`export const { f } = d` exports `d::f`) is the answer. A cycle ends the chase. A top-level lookup
    /// is remembered: recursive steps carry a populated `visited` set, whose contents change the answer, so only a fresh
    /// lookup is cached.
    pub fn find_exported_symbol(
        &self,
        ctx: &dyn ResolutionContext,
        file: &str,
        want: &ExportWant,
        language: Language,
        visited: &mut HashSet<String>,
        depth: usize,
    ) -> Option<Node> {
        if depth > 0 || !visited.is_empty() {
            return self.walk_exports(ctx, file, want, language, visited, depth);
        }
        let rest = format!(
            "{}{}\0{}\0{}",
            u8::from(want.is_default),
            u8::from(want.is_namespace),
            want.exported_name,
            want.member_name.as_deref().unwrap_or("")
        );
        let key = cache_key(file, language, &rest);
        if let Some(hit) = self.symbols.borrow().get(&key) {
            return hit.clone();
        }
        let found = self.walk_exports(ctx, file, want, language, visited, depth);
        self.symbols.borrow_mut().insert(key, found.clone());
        found
    }

    fn walk_exports(
        &self,
        ctx: &dyn ResolutionContext,
        file: &str,
        want: &ExportWant,
        language: Language,
        visited: &mut HashSet<String>,
        depth: usize,
    ) -> Option<Node> {
        if depth > REEXPORT_MAX_DEPTH || !visited.insert(file.to_string()) {
            return None;
        }
        let member = want.member_name.as_deref().filter(|m| !m.is_empty());
        if want.is_default {
            // What the file's own `export default` statement exports beats any guess; an anonymous default is no node
            // at all, and no neighbour is it.
            match stated_default_export(file, ctx) {
                StatedDefault::Anonymous => return None,
                StatedDefault::Node(node) => return Some(node),
                StatedDefault::Unstated => {}
            }
            // CommonJS states its default outright, so it is tried before the guess, which reads a neighbour flagged
            // exported by another route, such as `export function` (import-resolver.ts:4316-4329 at 4fdda779).
            if let Some(stated) =
                self.common_js_export(ctx, file, want, language, visited, depth)
            {
                return Some(stated);
            }
            if let Some(direct) = unstated_default_guess(file, ctx) {
                return Some(direct);
            }
        } else if let (true, Some(member)) = (want.is_namespace, member) {
            if let Some(direct) = exported_by_name(file, member, ctx) {
                return Some(direct);
            }
            // `module.exports = require('./lib/m')` forwards the whole module (import-resolver.ts:4340-4344).
            if let Some(forwarded) =
                self.common_js_export(ctx, file, want, language, visited, depth)
            {
                return Some(forwarded);
            }
        } else {
            if let Some(direct) = exported_by_name(file, &want.exported_name, ctx) {
                return Some(direct);
            }
            // `require('./x').default` reads the `default` property of module.exports. A module written as an ES
            // module sets it to its default export, which is no named export. Only in the module asked for: `export *
            // from` never forwards a default.
            if depth == 0
                && want.exported_name == "default"
                && is_esm_language(language)
                && has_esm_default_export(file, ctx)
            {
                if let Some(default) = esm_default_export(file, ctx) {
                    return Some(default);
                }
            }
        }
        // When `export * as <head> from` names the head of a dotted member (`core.fn`), the fork returns that module's
        // answer and never reaches `exportedMember` (import-resolver.ts:4396-4407 at 4fdda779). `follow_re_exports`
        // returns the same answer; when it is none, `exported_member` finds none either, since it matches the whole
        // dotted name against a node's name.
        self.follow_re_exports(ctx, file, want, language, visited, depth)
            .or_else(|| exported_member(file, want, ctx))
    }
}
