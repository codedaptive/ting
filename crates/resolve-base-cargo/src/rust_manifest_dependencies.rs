//! `rust_manifest_dependencies`: every dependency a Cargo manifest names.

use std::sync::OnceLock;

use regex::Regex;

use super::dependency_kind::DependencyKind;
use super::manifest_dependency::ManifestDependency;

fn header_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"^(?:(workspace)\.|target\..+\.)?(dev-|build-)?dependencies(?:\.([A-Za-z0-9_-]+))?$")
            .expect("literal regex")
    })
}

fn entry_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r#"^"?([A-Za-z0-9_-]+)"?\s*(?:\.\s*([A-Za-z_-]+)\s*)?=\s*(.*)$"#).expect("literal regex")
    })
}

fn field_re(i: usize) -> &'static Regex {
    static RES: OnceLock<[Regex; 3]> = OnceLock::new();
    &RES.get_or_init(|| {
        [r#"\bpackage\s*=\s*"([^"]+)""#, r#"\bpath\s*=\s*"([^"]+)""#, r"\bworkspace\s*=\s*true\b"]
            .map(|p| Regex::new(p).expect("literal regex"))
    })[i]
}

/// The dependency `name` of `kind`, added on its first mention.
fn entry(deps: &mut Vec<ManifestDependency>, kind: DependencyKind, name: &str) -> usize {
    let key = name.replace('-', "_");
    if let Some(i) = deps.iter().position(|d| d.kind == kind && d.key == key) {
        return i;
    }
    deps.push(ManifestDependency { pkg: key.clone(), key, renamed: false, path: None, workspace: false, kind });
    deps.len() - 1
}

/// Reads `package` (which marks the dependency renamed), `path` and `workspace = true` from a dependency's fields.
fn read(dep: &mut ManifestDependency, fields: &str) {
    if let Some(pkg) = field_re(0).captures(fields).and_then(|c| c.get(1)) {
        dep.pkg = pkg.as_str().replace('-', "_");
        dep.renamed = true;
    }
    if let Some(at) = field_re(1).captures(fields).and_then(|c| c.get(1)) {
        dep.path = Some(at.as_str().replace('\\', "/"));
    }
    if field_re(2).is_match(fields) {
        dep.workspace = true;
    }
}

/// A Cargo manifest's dependencies, however each is written (the fork's `rustManifestDependencies`): `foo = "1"`, an
/// inline table, dotted keys (`foo.workspace = true`) or a `[dependencies.foo]` table of its own; in the order first
/// named, once per table kind.
pub fn rust_manifest_dependencies(text: &str) -> Vec<ManifestDependency> {
    let mut deps: Vec<ManifestDependency> = Vec::new();
    let mut kind: Option<DependencyKind> = None;
    let mut table: Option<usize> = None;
    for raw in text.lines() {
        let line = raw.split('#').next().unwrap_or_default().trim();
        let header = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')).filter(|h| !h.is_empty() && !h.contains(']'));
        if let Some(header) = header {
            let caps = header_re().captures(header.trim());
            let of = caps.as_ref().map(|m| match (m.get(1), m.get(2).map(|d| d.as_str())) {
                (Some(_), _) => DependencyKind::Workspace,
                (None, Some("dev-")) => DependencyKind::Dev,
                (None, Some(_)) => DependencyKind::Build,
                (None, None) => DependencyKind::Normal,
            });
            let named = caps.as_ref().and_then(|m| m.get(3)).map(|n| n.as_str().to_string());
            kind = if named.is_none() { of } else { None };
            table = of.zip(named).map(|(of, name)| entry(&mut deps, of, &name));
            continue;
        }
        if let Some(t) = table {
            read(&mut deps[t], line);
            continue;
        }
        let Some(of) = kind else {
            continue;
        };
        if let Some(c) = entry_re().captures(line) {
            let fields = match c.get(2) {
                Some(field) => format!("{} = {}", field.as_str(), &c[3]),
                None => c[3].to_string(),
            };
            let i = entry(&mut deps, of, &c[1]);
            read(&mut deps[i], &fields);
        }
    }
    deps
}
