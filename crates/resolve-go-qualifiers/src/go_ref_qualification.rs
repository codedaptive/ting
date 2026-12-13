//! `go_ref_qualification`: the package a Go reference is written through.

use std::sync::LazyLock;

use regex::Regex;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::{EdgeKind, ReferenceKind};

use crate::go_ref_line::go_ref_line;
use crate::go_ref_local_decl::go_ref_local_decl;
use crate::go_written_qualifier::go_written_qualifier;
use resolve_base_text::is_ascii_identifier;
use resolve_go_memo::{GoMemo, GoQualification};

// A declared type written through a package (`*clocktesting.FakeClock`): the package; a compile error reads none.
static QUALIFIED_TYPE: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"^[*&\s]*([A-Za-z_][A-Za-z0-9_]*)\.[A-Za-z_][A-Za-z0-9_]*$"));

/// The package `r` is written through and the file's import of it, read from the reference itself when dotted
/// (only its first segment can be a package: `klog` in `klog.Infof`), else from its line (`go_written_qualifier`),
/// since the index keeps only the name (fork `goRefQualification`, `src/resolution/name-matcher.ts:3096-3146`).
/// Empty for an `imports` reference, a last segment that is no identifier, or a name written bare. A dotted call
/// whose qualifier is a parameter or local of the function around it is a call on that variable: it has no
/// qualifier, and `type_package` is the import its declared type (or the package its value comes from) is read
/// through. Memoized per file, line, column and name.
pub fn go_ref_qualification(r: &UnresolvedRef, ctx: &dyn ResolutionContext, memo: &GoMemo) -> GoQualification {
    if r.reference_kind == ReferenceKind::Edge(EdgeKind::Imports) {
        return GoQualification::default();
    }
    let name = r.reference_name.rsplit('.').next().unwrap_or_default();
    if !is_ascii_identifier(name) {
        return GoQualification::default();
    }
    let key = format!("{}\0{}\0{}\0{}", r.file_path, r.line, r.column, r.reference_name);
    if let Some(hit) = memo.qualifications.borrow().get(&key) {
        return hit.clone();
    }
    let dotted = r.reference_name.split_once('.');
    let written = match dotted {
        Some((head, _)) => is_ascii_identifier(head).then(|| head.to_string()),
        None => go_ref_line(r, ctx, &memo.packages)
            .and_then(|(line, at)| go_written_qualifier(&line, at, name).map(str::to_string)),
    };
    let imports = memo.packages.imports(ctx, &r.file_path);
    let import_named = |local: &str| imports.iter().find(|i| i.local_name == local).cloned();
    let mut found = GoQualification {
        imported: written.as_deref().and_then(import_named),
        written,
        type_package: None,
    };
    let call = r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls);
    if found.imported.is_some() && dotted.is_some() && call {
        if let Some(local) = found.written.as_deref().and_then(|w| go_ref_local_decl(w, r, ctx, memo)) {
            let from_type = local.type_.as_deref().and_then(type_qualifier);
            found = GoQualification {
                type_package: from_type.or(local.from).as_deref().and_then(import_named),
                ..GoQualification::default()
            };
        }
    }
    memo.qualifications.borrow_mut().insert(key, found.clone());
    found
}

/// The package a declared type is written through, if it is `pkg.T` behind any `*`, `&` or spaces.
fn type_qualifier(written: &str) -> Option<String> {
    let pattern = QUALIFIED_TYPE.as_ref().ok()?;
    pattern.captures(written).map(|c| c[1].to_string())
}
