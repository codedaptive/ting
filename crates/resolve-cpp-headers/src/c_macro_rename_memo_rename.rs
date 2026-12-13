//! `CMacroRenameMemo::rename`.

use std::collections::HashSet;

use crate::c_macro_header_renames::c_macro_header_renames;
use crate::c_macro_rename_memo::CMacroRenameMemo;
use crate::cpp_includer_memo::CppIncluderMemo;
use resolve_cpp_macros::CppMacroMemo;
use resolve_cpp_macros::directive_lines;
use crate::index_c_macro_renames::index_c_macro_renames;
use crate::is_c_header_file::is_c_header_file;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::shared::Language;

impl CMacroRenameMemo {
    /// The one name `name` is renamed to at `line` of `file`, by the file or by what it includes (fork `cMacroRename`,
    /// c-macro-renames.ts:76-105). A rename counts where its file is `file` or includes into it; renames that
    /// disagree give none. What the files say is remembered per file and name; whether the macro is defined at `line`
    /// is asked every time.
    #[allow(clippy::too_many_arguments)]
    pub fn rename(
        &self,
        name: &str,
        file: &str,
        line: u32,
        language: Language,
        ctx: &dyn ResolutionContext,
        includers: &CppIncluderMemo,
        macros: &CppMacroMemo,
        imports: &JsImportResolver,
    ) -> Option<String> {
        let candidates = self.rename_candidates(name, file, ctx);
        if candidates.is_empty() {
            return None;
        }
        let key = (file.to_owned(), name.to_owned());
        let cached = self.answers.borrow().get(&key).cloned();
        let renamed = cached.unwrap_or_else(|| {
            let renames: HashSet<String> = candidates
                .iter()
                .filter(|candidate| *candidate == file || includers.includers(candidate, ctx, imports).contains(file))
                .flat_map(|candidate| {
                    index_c_macro_renames(&directive_lines(&ctx.read_file(candidate).unwrap_or_default()).join("\n"))
                })
                .filter_map(|(renamed, target)| (renamed == name).then_some(target))
                .collect();
            let renamed = if renames.len() == 1 { renames.into_iter().next() } else { None };
            self.answers.borrow_mut().insert(key, renamed.clone());
            renamed
        });
        renamed.filter(|_| macros.defined_at(name, file, line, language, ctx, imports))
    }

    /// The files whose `#define`s rename `name` that `file` may see: each header that does, then `file` itself when it
    /// is a source file that does (the fork's `byName` entry, c-macro-renames.ts:84-89, with a source file's renames
    /// kept to itself). The header pass and the source file's read are made once.
    fn rename_candidates(&self, name: &str, file: &str, ctx: &dyn ResolutionContext) -> Vec<String> {
        let mut files = self
            .headers
            .borrow_mut()
            .get_or_insert_with(|| c_macro_header_renames(ctx))
            .get(name)
            .cloned()
            .unwrap_or_default();
        if is_c_header_file(file) {
            return files;
        }
        let in_file = self
            .sources
            .borrow_mut()
            .entry(file.to_owned())
            .or_insert_with(|| {
                index_c_macro_renames(&ctx.read_file(file).unwrap_or_default()).into_iter().map(|(n, _)| n).collect()
            })
            .contains(name);
        if in_file {
            files.push(file.to_owned());
        }
        files
    }
}
