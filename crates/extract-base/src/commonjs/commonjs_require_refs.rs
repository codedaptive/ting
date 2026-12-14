//! `commonjs_require_refs`: the fork's `commonJsRequireRefs` (`src/extraction/commonjs-requires.ts`).

use std::collections::HashSet;

use super::strip_c_style_comments;
use ::shared_model::EdgeKind;
use ::shared_model::Language;
use ::shared_model::ReferenceKind;
use ::shared_model::UnresolvedReference;
use ::source_model::js::is_js_space;
use ::source_model::js::is_word;
use ::source_model::js::js_trim;
use ::source_model::js::js_view;

/// The `imports` references a CommonJS `require('…')` makes, read from the source after extraction as the fork reads
/// them beside the kernel's tables: one per distinct local specifier (a relative or rooted path, or a project alias
/// such as `@/x`, `~/x` or `#x`; a package is outside the index), from the file node, at the call's line and UTF-16
/// column. Only JavaScript, JSX, TypeScript and TSX; comments are blanked first, a member's `foo.require(…)`, a
/// template literal with a `${…}` hole and TypeScript's `import x = require('y')` (an import statement already)
/// make none.
pub fn commonjs_require_refs(file_path: &str, source: &str, language: Language) -> Vec<UnresolvedReference> {
    let commonjs = matches!(
        language,
        Language::Javascript | Language::Jsx | Language::Typescript | Language::Tsx
    );
    if !commonjs || !source.contains("require") {
        return Vec::new();
    }
    let units: Vec<u16> = source.encode_utf16().collect();
    let safe = strip_c_style_comments(&units, true);
    let view = js_view(&safe);
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    let mut at = 0;
    while let Some(k) = view[at..].windows(7).position(|w| w == b"require") {
        let start = at + k;
        let Some((spec_start, spec_end, end)) = require_call(&view, start) else {
            at = start + 1;
            continue;
        };
        at = end;
        let specifier = js_trim(&view[spec_start..spec_end]);
        let trim_from = spec_start + view[spec_start..spec_end].iter().position(|&b| !is_js_space(b)).unwrap_or(0);
        let spec_units = &safe[trim_from..trim_from + specifier.len()];
        if !is_local(specifier) || seen.contains(spec_units) {
            continue;
        }
        let line_start = view[..start].iter().rposition(|&b| b == b'\n').map_or(0, |i| i + 1);
        if is_import_equals(&view[line_start..start]) {
            continue;
        }
        seen.insert(spec_units.to_vec());
        out.push(UnresolvedReference {
            from_node_id: format!("file:{file_path}"),
            reference_name: String::from_utf16_lossy(spec_units),
            reference_kind: ReferenceKind::Edge(EdgeKind::Imports),
            line: view[..start].iter().filter(|&&b| b == b'\n').count() as u32 + 1,
            column: (start - line_start) as u32,
            file_path: Some(file_path.to_string()),
            language: Some(language),
            candidates: None,
            row_id: None,
            ..Default::default()
        });
    }
    out
}

/// `(?<![\w$.])require\s*\(\s*(?:'…'|"…"|`…`)\s*\)` at `start`: the specifier's span and the end of the call.
fn require_call(view: &[u8], start: usize) -> Option<(usize, usize, usize)> {
    if start > 0 && (is_word(view[start - 1]) || matches!(view[start - 1], b'$' | b'.')) {
        return None;
    }
    let skip = |mut i: usize| {
        while i < view.len() && is_js_space(view[i]) {
            i += 1;
        }
        i
    };
    let mut i = skip(start + 7);
    if view.get(i) != Some(&b'(') {
        return None;
    }
    i = skip(i + 1);
    let quote = *view.get(i).filter(|q| matches!(q, b'\'' | b'"' | b'`'))?;
    let spec_start = i + 1;
    let mut j = spec_start;
    while j < view.len() && view[j] != quote && view[j] != b'\n' && !(quote == b'`' && view[j] == b'$') {
        j += 1;
    }
    if j == spec_start || view.get(j) != Some(&quote) {
        return None;
    }
    let close = skip(j + 1);
    (view.get(close) == Some(&b')')).then_some((spec_start, j, close + 1))
}

/// The fork's `LOCAL_SPECIFIER`: `^(?:\.{1,2}(?:\/|$)|\/|[@~]\/|#)`.
fn is_local(spec: &[u8]) -> bool {
    // `\.{1,2}` backtracking to one dot can only help when the second unit is `/` or the end, which two dots exclude.
    let dots = spec.iter().take(2).take_while(|&&b| b == b'.').count();
    (dots > 0 && matches!(spec.get(dots), None | Some(b'/')))
        || spec.first() == Some(&b'/')
        || spec.first() == Some(&b'#')
        || (matches!(spec.first(), Some(b'@' | b'~')) && spec.get(1) == Some(&b'/'))
}

/// The fork's `IMPORT_EQUALS` on the line before the call: `\bimport\s+(?:type\s+)?[\w$]+\s*=\s*$`.
fn is_import_equals(before: &[u8]) -> bool {
    let trim_end = |t: &[u8]| t.len() - t.iter().rev().take_while(|&&b| is_js_space(b)).count();
    let t = &before[..trim_end(before)];
    let Some(t) = t.strip_suffix(b"=") else { return false };
    let t = &t[..trim_end(t)];
    let name = t.iter().rev().take_while(|&&b| is_word(b) || b == b'$').count();
    let rest = &t[..t.len() - name];
    let gap = &rest[..trim_end(rest)];
    if name == 0 || gap.len() == rest.len() {
        return false;
    }
    let ends_with_import = |t: &[u8]| t.ends_with(b"import") && (t.len() == 6 || !is_word(t[t.len() - 7]));
    if ends_with_import(gap) {
        return true;
    }
    gap.strip_suffix(b"type").is_some_and(|g| {
        let inner = &g[..trim_end(g)];
        inner.len() < g.len() && ends_with_import(inner)
    })
}
