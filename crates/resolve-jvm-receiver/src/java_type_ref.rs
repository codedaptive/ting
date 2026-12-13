//! `java_type_ref`: a Java type written in a file, as the project type it names.

use crate::jvm_type_decls::jvm_type_decls;
use resolve_base_model::context::ResolutionContext;
use resolve_base_imports::extract_import_mappings;
use shared_model::Language;
use shared_model::Node;

/// A short all-caps name (`T`, `VH`; the fork's `^[A-Z][A-Z0-9]{0,2}$`), taken for a type parameter.
fn is_short_caps(name: &str) -> bool {
    (1..=3).contains(&name.len())
        && name.starts_with(|c: char| c.is_ascii_uppercase())
        && name.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
}

/// Whether `decl` is the type one of `fqns` names (fork `declaresJvmFqn`, `name-matcher.ts:21501-21512`): its
/// qualified name read dotted, or its file path without the extension, is the FQN (or ends with it as a path); a
/// Kotlin or Scala declaration, whose qualified name carries no package, also counts when it sits in the package's
/// directory.
fn declares_jvm_fqn(decl: &Node, fqns: &[String]) -> bool {
    let dotted = decl.qualified_name.replace("::", ".");
    let path = decl.file_path.replace('\\', "/");
    let file = match path.rfind('.') {
        Some(i) if path[i + 1..].bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') && i + 1 < path.len() => {
            &path[..i]
        }
        _ => path.as_str(),
    };
    let dir = &path[..path.rfind('/').map_or(0, |i| i + 1)];
    fqns.iter().any(|fqn| {
        let fqn_path = fqn.replace('.', "/");
        if dotted == *fqn || file == fqn_path || file.ends_with(&format!("/{fqn_path}")) {
            return true;
        }
        let package_path = &fqn_path[..fqn_path.rfind('/').map_or(0, |i| i + 1)];
        decl.language != Language::Java
            && !package_path.is_empty()
            && (dir == package_path || dir.ends_with(&format!("/{package_path}")))
    })
}

/// The class chain a Java type written in `file_path` (`jvm_type_name`'s form) names in the project, for
/// `resolve_method_on_type` (fork `javaTypeRef`, `name-matcher.ts:21595-21629`, its `name`): `None` for a library
/// type. A short all-caps name is kept as written. Otherwise the project must declare a JVM type of the outer name.
/// A package written before it, or else the file's imports of that name, pin which: one of those declarations must be
/// the type the FQN names, and each nested segment its nested type, else `None` (`import com.google...CompilationRule`
/// beside a project `TypesEclipseTest.CompilationRule`); the pinned declaration's chain is its qualified name without
/// a Java package. With no pin, the chain as written.
///
/// Not ported: the fork's `isJavaTypeNameable` visibility test of unpinned declarations, and its check that an
/// unpinned nested chain exists.
pub(crate) fn java_type_ref(written: &str, file_path: &str, ctx: &dyn ResolutionContext) -> Option<String> {
    let head = written.find("::").map_or(written, |i| &written[..i]);
    let package_dot = head.rfind('.');
    let chain: Vec<&str> = package_dot.map_or(written, |i| &written[i + 1..]).split("::").collect();
    let outer = chain[0];
    if package_dot.is_none() && chain.len() == 1 && is_short_caps(outer) {
        return Some(outer.to_owned());
    }
    let decls = jvm_type_decls(outer, ctx);
    if decls.is_empty() {
        return None;
    }
    let pins: Vec<String> = match package_dot {
        Some(i) => vec![format!("{}.{outer}", &head[..i])],
        None => ctx.read_file(file_path).map_or_else(Vec::new, |text| {
            extract_import_mappings(file_path, &text, Language::Java)
                .into_iter()
                .filter(|m| m.local_name == outer)
                .map(|m| m.source)
                .collect()
        }),
    };
    if pins.is_empty() {
        return Some(chain.join("::"));
    }
    let mut decl = decls.into_iter().find(|d| declares_jvm_fqn(d, &pins))?;
    for segment in &chain[1..] {
        let nested = format!("{}::{segment}", decl.qualified_name);
        decl = jvm_type_decls(segment, ctx).into_iter().find(|n| n.qualified_name == nested)?;
    }
    let segments: Vec<&str> = decl.qualified_name.split("::").collect();
    let packaged = decl.language == Language::Java
        && segments.len() > 1
        && segments[0].starts_with(|c: char| c.is_ascii_lowercase());
    Some(segments[usize::from(packaged)..].join("::"))
}
