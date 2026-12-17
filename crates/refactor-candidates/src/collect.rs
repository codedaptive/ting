//! Establish dependencies before considering a binding that rests on a name alone.
use super::definitions::place;
use super::{Model, Set, UnitIndex};
use shared_model::EdgeKind;

pub(super) fn collect(index: &UnitIndex) -> Model {
    let u = &index.units;
    let mut m = Model {
        deps: u.dependencies.clone(),
        test_deps: u.rust_imports.clone(),
        ..Default::default()
    };
    super::definitions::definitions(index, &mut m);
    let mut uses = vec![];
    let imports: Set<_> = index
        .edges
        .iter()
        .filter(|(e, _)| e.kind == EdgeKind::Imports)
        .filter_map(|(e, _)| Some((&index.nodes.get(&e.source)?.file_path, &e.target)))
        .collect();
    super::definitions::local_references(index, &imports, &mut m);
    for (edge, guess) in &index.edges {
        let (Some(src), Some(dst)) = (index.nodes.get(&edge.source), index.nodes.get(&edge.target)) else {
            continue;
        };
        let (Some(a), Some(c)) = (u.folders.get(&src.file_path), u.folders.get(&dst.file_path)) else {
            continue;
        };
        let line = edge.line.unwrap_or(src.start_line);
        if src.id == dst.id && edge.kind != EdgeKind::Calls {
            continue;
        }
        let mut site = place(src, a, u);
        site.line = line;
        site.column = edge.column;
        let method = edge
            .metadata
            .as_ref()
            .and_then(|v| v.get("resolvedBy"))
            .and_then(|v| v.as_str());
        let import = edge.kind == EdgeKind::Imports
            || u.imports_at.get(&src.file_path).is_some_and(|s| s.contains(&line));
        let target = place(dst, c, u);
        if matches!(edge.kind, EdgeKind::Contains | EdgeKind::Exports) {
            continue;
        }
        if m.functions.contains_key(&src.id) && !import {
            m.requires.entry(src.id.clone()).or_default().insert(c.clone());
        }
        if a != c && u.rust_imports.get(a).is_some_and(|d| !d.contains(c)) {
            if !import {
                m.blocked.insert(dst.id.clone());
            }
            continue;
        }
        if !import
            && a != c
            && u.bindings
                .get(&src.file_path)
                .and_then(|b| b.get(&dst.name))
                .is_some_and(|origins| !origins.contains(c))
        {
            m.blocked.insert(dst.id.clone());
            continue;
        }
        if src.file_path != dst.file_path
            && method == Some("function-ref")
            && !imports.contains(&(&src.file_path, &dst.id))
        {
            continue;
        }
        if method == Some("instance-method") {
            if let Some(name) = edge
                .metadata
                .as_ref()
                .and_then(|v| v.get("refName"))
                .and_then(|v| v.as_str())
            {
                if let Some((ty, _)) = name.rsplit_once("::") {
                    if !dst.qualified_name.starts_with(&format!("{ty}::")) {
                        continue;
                    }
                }
            }
        }
        if import {
            if a != c && edge.kind == EdgeKind::Imports {
                if u.unbound.contains(&(src.file_path.clone(), dst.name.clone())) {
                    m.blocked.insert(dst.id.clone());
                }
                if let Some(name) = u.reexports.get(&(src.file_path.clone(), line, dst.name.clone())) {
                    site.item = format!("{}::{}", src.file_path, name);
                    m.wrappers
                        .entry((a.clone(), dst.id.clone()))
                        .or_default()
                        .insert(site.clone());
                }
                if u.dependencies.get(a).is_some_and(|deps| deps.contains(c))
                    || !u.imports_at.contains_key(&src.file_path) && !matches!(method, Some("framework" | "exact-match"))
                {
                    m.link(site, c, u);
                }
            }
            continue;
        }
        if !m.functions.contains_key(&src.id) {
            continue;
        }
        let uncertain = *guess || a != c && method == Some("exact-match");
        if *guess {
            m.guesses += 1;
        }
        if !uncertain {
            m.link(site.clone(), c, u);
        }
        uses.push((site, target, edge, uncertain));
    }
    for (mut site, target, e, uncertain) in uses {
        let (a, c) = (&site.unit, &target.unit);
        if a != c
            && uncertain
            && !m.deps.get(a).is_some_and(|d| d.contains(c))
            && !m.test_deps.get(a).is_some_and(|d| d.contains(c))
        {
            continue;
        }
        if m.functions.contains_key(&e.target) {
            m.callers.entry(e.target.clone()).or_default().insert(site.clone());
        }
        if a == c {
            continue;
        }
        if e.kind == EdgeKind::Calls && u.public.contains(&e.source)
            && u.forwards.get(&e.source) == Some(&site.line)
        {
            m.wrappers
                .entry((a.clone(), e.target.clone()))
                .or_default()
                .insert(site.clone());
        }
        site.item = target.item;
        m.uses.entry((a.clone(), e.target.clone())).or_default().insert(site);
    }
    m
}
