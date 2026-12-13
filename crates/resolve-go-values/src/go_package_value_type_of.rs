//! `go_package_value_type_of`: the type a Go package-level variable or constant's spec writes or its value gives.

use std::sync::LazyLock;
use regex::Regex;
use resolve_base_model::context::ResolutionContext;
use shared_model::{Node, NodeKind};
use resolve_go_declarations::is_go_type_keyword;
use resolve_go_types::is_go_outside_package;
use resolve_go_packages::{go_import_package_dir, go_package_types};
use resolve_go_memo::GoMemo;

/// A line of nothing but a comment, or blank (fork line 26328).
static SKIPPED: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^\s*(?:$|/\*|\*)").ok());
/// `var name T = v`, `const ( name T = v`, a group's `name, other = v`: the names, then the rest (fork line 26330).
static SPEC: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"^\s*(?:(?:var|const)\s*(?:\(\s*)?)?([A-Za-z_][A-Za-z0-9_]*(?:\s*,\s*[A-Za-z_][A-Za-z0-9_]*)*)(.*)$")
        .ok()
});
/// A line opening a `var` or `const` declaration (fork line 26335).
static OPENS: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^\s*(?:var|const)(?-u:\b)").ok());
/// A composite literal or a call: `&pkg.T{`, `T[int](` (fork line 26354).
static VALUE: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"^\s*&?\s*(?:([A-Za-z_][A-Za-z0-9_]*)\s*\.\s*)?([A-Za-z_][A-Za-z0-9_]*)\s*(?:\[[^\]\n]*\]\s*)?([({])")
        .ok()
});

/// A value's spec is looked for on the lines after its own less this many, its own included (fork line 26325).
const SPEC_LINES: u32 = 200;

/// The type the Go package-level variable or constant `n` is declared with, read from its spec: `*zap.Logger` in
/// `var lg *zap.Logger`, `Role` in `RoleEndpoint Role = "endpoints"`, the type of a composite literal (`var r =
/// &Registry{}`) or of a conversion (`var p = Role("pod")`) it is set to, and for a constant written alone in a
/// `const ( … )` group, what the spec above it says, which Go repeats (fork `goPackageValueType`,
/// `src/resolution/name-matcher.ts:26311-26346`). `Some(None)` for a value a package from outside the project hands
/// out (`var errX = errors.New(…)`). `None` when the spec says no type (a value a project function returns, an
/// untyped constant) or can't be read.
pub fn go_package_value_type_of(
    n: &Node,
    ctx: &dyn ResolutionContext,
    go: &GoMemo,
) -> Option<Option<GoPackageValueType>> {
    let lines = go.packages.lines(ctx, &n.file_path)?;
    let (skipped, spec_re, opens) = (SKIPPED.as_ref()?, SPEC.as_ref()?, OPENS.as_ref()?);
    let own_at = n.start_line.checked_sub(1)?;
    for i in ((n.start_line + 1).saturating_sub(SPEC_LINES)..=own_at).rev() {
        let raw = lines.get(usize::try_from(i).ok()?).map_or("", String::as_str);
        let line = raw.split_once("//").map_or(raw, |(code, _)| code);
        let own = i == own_at;
        if !own && skipped.is_match(line) {
            continue;
        }
        let spec = spec_re.captures(line)?;
        if own && !spec[1].split(',').any(|name| name.trim() == n.name) {
            return None;
        }
        let rest = spec[2].trim();
        if rest.is_empty() {
            // A constant written alone in its group repeats the spec above it.
            if n.kind != NodeKind::Constant || opens.is_match(line) {
                return None;
            }
            continue;
        }
        let eq = assignment(rest);
        let written = eq.map_or(rest, |eq| &rest[..eq]).trim();
        if written.contains([':', '"', '\'', '`']) {
            return None;
        }
        if !written.is_empty() {
            return Some(Some(GoPackageValueType { written: written.to_string(), file: n.file_path.clone() }));
        }
        return go_value_type(&rest[eq? + 1..], &n.file_path, ctx, go);
    }
    None
}

/// The offset of the first `=` no `=` follows (fork `/=(?!=)/`).
fn assignment(text: &str) -> Option<usize> {
    let bytes = text.as_bytes();
    (0..bytes.len()).find(|&i| bytes[i] == b'=' && bytes.get(i + 1) != Some(&b'='))
}

/// The type a Go value gives a declaration that writes none: a composite literal's (`&Registry{…}`, `pkg.T{…}`) or
/// a conversion's (`Role("pod")`, `pkg.T(x)`) (fork `goValueType`, `src/resolution/name-matcher.ts:26348-26364`).
/// `Some(None)` for what a package from outside the project hands out (`errors.New(…)`), and for an anonymous
/// struct; `None` otherwise.
fn go_value_type(
    value: &str,
    file: &str,
    ctx: &dyn ResolutionContext,
    go: &GoMemo,
) -> Option<Option<GoPackageValueType>> {
    let m = VALUE.as_ref()?.captures(value)?;
    let qualifier = m.get(1).map(|q| q.as_str());
    let name = &m[2];
    if qualifier.is_some_and(|q| is_go_outside_package(q, file, ctx, go)) {
        return Some(None);
    }
    let written = qualifier.map_or_else(|| name.to_string(), |q| format!("{q}.{name}"));
    let typed = Some(Some(GoPackageValueType { written, file: file.to_string() }));
    if &m[3] == "{" {
        return if is_go_type_keyword(name) { Some(None) } else { typed };
    }
    // A call is a conversion when it names a type of its package.
    let dir = match qualifier {
        Some(q) => go_import_package_dir(ctx, &go.packages, q, file).flatten(),
        None => go.packages.bare_type_dir(ctx, name, file),
    };
    if dir.is_some_and(|dir| !go_package_types(ctx, name, &dir).is_empty()) {
        typed
    } else {
        None
    }
}

/// A Go package-level value's type as its declaration writes it, with the declaring file (fork `GoPackageValueType`,
/// `src/resolution/name-matcher.ts:26308-26309`, less its null, which is `Some(None)` here).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GoPackageValueType {
    pub written: String,
    pub file: String,
}
