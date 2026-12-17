//! Read workspace membership once per answer and bind import statements to indexed files.
use graph_data::GraphError;
use graph_api::IndexRead;
use index_data::units::Units;
use resolve_base_model::context::ResolutionContext;
use resolve_base_modules::build_python_module_index;
use resolve_base_paths::dir_of;
use resolve_rust_cargo::rust_crate_dir_of;
use resolve_rust_context::{rust_crate_graph_of, RustCx};
use resolve_scope_data::RustMemo;
use shared_model::{Language, NodeKind};
use std::collections::{BTreeMap, BTreeSet};

use refactor_units::folder;

/// Build a unit view from the same resolver context as indexing. Do not attribute edited bodies to old nodes.
pub fn units(graph: &dyn IndexRead, ctx: &dyn ResolutionContext) -> Result<Units, GraphError> {
    let mut out = Units {
        revision: Some(graph.revision()?),
        ..Default::default()
    };
    let cx = RustCx {
        ctx,
        memo: &RustMemo::default(),
    };
    let rust = rust_crate_graph_of(cx);
    let mut surface = super::surface::Surface::default();
    let python = build_python_module_index(ctx);
    super::facts::manifests(&rust, &mut out);
    let mut unknown = BTreeMap::new();
    let mut dynamic = 0;
    let mut stale = vec![];
    let mut names = BTreeSet::new();
    let mut facts = super::facts::Facts::read(graph)?;
    let mut missing = 0;
    for file in graph.all_files()? {
        let path = &file.path;
        let py = file.language == Language::Python;
        let unit = if py {
            refactor_units::python_unit(path, &mut out)
        } else if file.language == Language::Rust {
            let Some(dir) = rust_crate_dir_of(path, &rust) else {
                continue;
            };
            folder(&dir)
        } else {
            out.unsupported
                .insert(folder(dir_of(path)), file.language.as_str().to_owned());
            continue;
        };
        out.folders.insert(path.clone(), unit.clone());
        let test = super::facts::is_test(path);
        if test {
            out.tests.insert(path.clone());
        }
        let src = ctx.read_file(path).unwrap_or_default();
        if source_model::hash_content(&src) != file.content_hash {
            stale.push(path.clone());
        }
        let empty = Default::default();
        let syntax = facts.files.get(path).unwrap_or(&empty);
        super::facts::file(&mut out, syntax, path, &unit, test);
        if py {
            refactor_units::bind(
                path, syntax, &facts.files, &mut out, &mut unknown,
                |statement| resolve_base_imports::extract_import_mappings(path, statement, Language::Python),
                |line, module, name, roots| python.import_site(path, line, module, name, roots),
                resolve_base_modules::is_python_external_head,
            );
        } else {
            if let Some(krate) = rust.crates.get(if unit == "." { "" } else { &unit }) {
                super::facts::rust(&mut out, syntax, path, &unit, &krate.keys);
            }
            surface.modules.insert(path.clone(), syntax.modules.clone());
        }
        let exports = py.then(|| resolve_base_imports::python_star_exports(&src)).flatten();
        for node in graph.nodes_by_file(path)? {
            if node.kind == NodeKind::Method && (py || node.visibility != Some(shared_model::Visibility::Public)) {
                dynamic += 1;
            }
            if !test && !py && syntax.public_types.contains(&node.name) {
                surface.record_type(&node, &unit);
            }
            if !matches!(node.kind, NodeKind::Function | NodeKind::Method) {
                continue;
            }
            names.insert(node.name.clone());
            let Some(data) = facts.functions.remove(&node.id) else {
                missing += 1;
                continue;
            };
            if let Some(line) = data.forwarded {
                out.forwards.insert(node.id.clone(), line);
            }
            if let Some(body) = data.body {
                out.bodies.insert(node.id.clone(), body);
            }
            if data.test {
                out.tests.insert(node.id.clone());
            }
            out.identifiers.insert(node.id.clone(), data.identifiers);
            if test || data.test {
                continue;
            }
            if py {
                let method = node.kind == NodeKind::Method;
                if refactor_units::visible(&node.name, &node.qualified_name, method, data.public, exports.as_ref()) {
                    out.public.insert(node.id);
                }
            } else if data.public {
                if node.kind == NodeKind::Method {
                    surface.method(&node, &unit);
                } else {
                    surface.functions.push((path.clone(), node.name, node.id));
                }
            }
        }
    }
    if missing > 0 {
        out.reasons.push((
            "not-indexed".into(),
            format!("{missing} definitions lack structural facts; rebuild the index"),
        ));
    }
    surface.exports(cx, &mut out.public);
    super::health::reasons(graph, &mut out, unknown, names, dynamic, stale)?;
    Ok(out)
}
