//! `extract_java_imports`: the names a Java or Kotlin file imports (fork `extractJavaImports`,
//! import-resolver.ts:2418-2445 at 4fdda779).

use resolve_base_cache::cached_regex::cached_regex;
use resolve_base_model::types::ImportMapping;

/// The fork's comment strips, `/\/\*[\s\S]*?\*\//g` then `/\/\/[^\n]*/g` (:2421-2423): plain text, no string
/// awareness, as the fork has.
const BLOCK_COMMENT: &str = r"(?s)/\*.*?\*/";
const LINE_COMMENT: &str = r"//[^\n]*";

/// The fork's `/^\s*import\s+(static\s+)?([\w.]+(?:\.\*)?)(?:\s+as\s+([\w]+))?\s*(?:;|$)/gm` (:2425), with
/// JavaScript's ASCII `\w` written out: the qualified name in group 2, a Kotlin alias in group 3.
const IMPORT: &str = r"(?m)^\s*import\s+(static\s+)?([A-Za-z0-9_.]+(?:\.\*)?)(?:\s+as\s+([A-Za-z0-9_]+))?\s*(?:;|$)";

/// The import mappings of Java or Kotlin `content`, read over comment-stripped text: one per
/// `import [static] a.b.C[;]` or Kotlin `import a.b.C as D`, bound under the alias or else the last dotted segment,
/// exporting that last segment, with the fully qualified name as source; never a default or namespace import. A
/// wildcard (`import a.b.*`) binds no single name and is skipped (:2430-2433). A pattern that fails to build
/// (`cached_regex` gives `None`) gives no mappings.
pub(super) fn extract_java_imports(content: &str) -> Vec<ImportMapping> {
    let (Some(block), Some(line), Some(import)) =
        (cached_regex(BLOCK_COMMENT), cached_regex(LINE_COMMENT), cached_regex(IMPORT))
    else {
        return Vec::new();
    };
    let without_blocks = block.replace_all(content, "");
    let code = line.replace_all(&without_blocks, "");
    import
        .captures_iter(&code)
        .filter(|m| !m[2].ends_with(".*"))
        .map(|m| {
            let fqn = &m[2];
            let last = fqn.rsplit('.').next().unwrap_or(fqn);
            ImportMapping {
                local_name: m.get(3).map_or(last, |alias| alias.as_str()).to_string(),
                exported_name: last.to_string(),
                source: fqn.to_string(),
                is_default: false,
                is_namespace: false,
                resolved_path: None,
            }
        })
        .filter(|m| !m.local_name.is_empty())
        .collect()
}
