//! How a Python file spells one module it imports.

use std::sync::LazyLock;

use ::regex::Regex;
use resolve_base_cache::cached_regex::cached_regex;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::ImportMapping;
use resolve_base_python_scope::python_member_lines;
use resolve_base_python_text::is_python_word_char;
use resolve_base_python::python_import_module_path;
use shared_model::Language;

use crate::blank_python_strings::blank_python_strings;
use crate::python_module_files::python_module_files;
use crate::module_aliases::ModuleAliases;
use resolve_import_scope::import_mappings_of;

/// The fork's `\bimport\s` (name-matcher.ts:1206), `\b` ASCII as in JavaScript.
static IMPORT: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"(?-u:\b)import\s").ok());

/// How `file_path` spells the module file `module_file` (fork `pythonModuleAliases`, name-matcher.ts:1198-1212):
/// for each of its Python import mappings whose module (`python_import_module_path` read by `python_module_files`,
/// fork `pythonImportedFiles`
/// :1220-1230, not memoized here) includes `module_file`, the spelling goes to `aliases` when the import names that
/// file alone and to `ambiguous` when it could name another file sharing the dotted tail. The spelling is the
/// mapping's local name, except for a plain `import a.b`: Python binds `a`, so the module is spelled `a.b`. The
/// mapping cannot tell `import a.b` from `import a.b as b`; a line of the file, strings blanked, spelling
/// `import ... a.b as b` (`a.b` not inside a longer dotted name) says it is an alias.
pub fn python_module_aliases(
    file_path: &str,
    module_file: &str,
    ctx: &dyn ResolutionContext,
) -> ModuleAliases {
    let mut out = ModuleAliases::default();
    let lines = python_member_lines(file_path, ctx);
    for m in import_mappings_of(file_path, Language::Python, ctx) {
        let files = python_module_files(&python_import_module_path(&m), file_path, ctx);
        if !files.iter().any(|f| f == module_file) {
            continue;
        }
        let plain_dotted = m.is_namespace
            && m.source.contains('.')
            && m.source.rsplit('.').next() == Some(m.local_name.as_str())
            && !lines.iter().any(|line| explicit_alias(&blank_python_strings(line), &m));
        let spelling = if plain_dotted { m.source } else { m.local_name };
        let spellings = if files.len() == 1 {
            &mut out.aliases
        } else {
            &mut out.ambiguous
        };
        if !spellings.contains(&spelling) {
            spellings.push(spelling);
        }
    }
    out
}

/// Whether `line` matches the fork's `\bimport\s[^\n]*(?<![\w.])<source>\s+as\s+<local>\b` (:1206), `\w` and `\b`
/// ASCII. Rust's regex has no look-behind, so each spelling of the source after the first `import` is checked by
/// hand to start where no word character or `.` precedes it.
fn explicit_alias(line: &str, m: &ImportMapping) -> bool {
    let Some(import) = IMPORT.as_ref().and_then(|re| re.find(line)) else {
        return false;
    };
    let Some(alias) =
        cached_regex(&format!(r"^\s+as\s+{}(?-u:\b)", ::regex::escape(&m.local_name)))
    else {
        return false;
    };
    let source = m.source.as_str();
    // Every start, overlapping ones included, as the regex tries each.
    (import.end()..line.len()).any(|at| {
        if !line.is_char_boundary(at) || !line[at..].starts_with(source) {
            return false;
        }
        let free = !line[..at]
            .chars()
            .next_back()
            .is_some_and(|c| is_python_word_char(c) || c == '.');
        free && alias.is_match(&line[at + source.len()..])
    })
}
