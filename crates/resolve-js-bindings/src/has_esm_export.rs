//! `has_esm_export`: whether JS/TS code exports in ESM form or declares into the global scope.

use resolve_base_cache::has_match;

/// Fork `HAS_ESM_EXPORT` (`name-matcher.ts:1950`): any line-initial `export` form, or a `declare global` block, which
/// gives names to every file. `code` is comment-stripped and string-blanked.
pub(crate) fn has_esm_export(code: &str) -> bool {
    has_match(r"(?m)^[ \t]*export[\s{*]|^[ \t]*declare\s+global\b", code)
}

/// Fork `HAS_CJS_EXPORT` (`name-matcher.ts:1951`): a CommonJS export in its dot or bracket form. Read on the raw
/// source because a template interpolation, which blanking empties, can hold one.
pub(crate) fn has_cjs_export(source: &str) -> bool {
    has_match(r"\bmodule\.exports\b|\bexports\s*[.\[]", source)
}

/// Fork `HAS_IMPORT_STATEMENT` (`name-matcher.ts:1936`): a line-initial `import` followed by a name, brace, star or
/// quote, so a dynamic `import(` does not count. `code` is comment-stripped and string-blanked.
pub(crate) fn has_import_statement(code: &str) -> bool {
    has_match(r#"(?m)^[ \t]*import[\s{*'"]"#, code)
}
