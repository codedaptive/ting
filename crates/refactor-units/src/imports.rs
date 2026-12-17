//! Bind recorded imports, including those inside a function, in search-path order.
use index_data::units::Units;
use shared_model::facts::FileFacts;
use resolve_base_model::types::ImportMapping;
use index_data::units::ImportSite;
use std::collections::BTreeMap;

/// Project each local import using the roots in effect at its line. Record unresolved project sites.
pub fn bind(
    path: &str,
    facts: &FileFacts,
    files: &BTreeMap<String, FileFacts>,
    out: &mut Units,
    missed: &mut BTreeMap<String, Vec<String>>,
    parse: impl Fn(&str) -> Vec<ImportMapping>,
    lookup: impl Fn(u32, &str, &str, &[String]) -> Option<ImportSite>,
    is_external: fn(&str) -> bool,
) {
    for line in &facts.unknown {
        missed.entry("sys.path.insert".into()).or_default().push(format!("{path}:{line}"));
    }
    let mut roots = facts.roots.clone();
    for &(line, ref key, ref tail) in &facts.symbolic {
        let value = facts
            .imports
            .iter()
            .filter(|s| s.0 < line)
            .flat_map(|s| parse(&s.1))
            .filter(|m| m.local_name == *key)
            .find_map(|m| {
                let site = lookup(line, &m.source, &m.exported_name, &[])?;
                files.get(&site.target)?.constants.get(&m.exported_name)
            });
        if let Some(base) = value {
            roots.push((line, resolve_base_paths::join_path(base, tail)));
        } else {
            missed
                .entry("sys.path.insert".into())
                .or_default()
                .push(format!("{path}:{line}"));
        }
    }
    roots.sort();
    for (line, statement, public) in &facts.imports {
        let search: Vec<_> = roots
            .iter()
            .rev()
            .filter(|(l, _)| l <= line)
            .map(|(_, d)| d.clone())
            .collect();
        let mappings = parse(statement);
        let mut resolve = |module: &str, name: &str, local: &str| {
            if let Some(site) = lookup(*line, module, name, &search) {
                let owner = out.folders.get(&site.target).cloned()
                    .unwrap_or_else(|| super::folder(resolve_base_paths::dir_of(&site.target)));
                out.bindings
                    .entry(path.into())
                    .or_default()
                    .entry(local.into())
                    .or_default()
                    .insert(owner);
                if *public
                    && !out.tests.contains(path)
                    && !name.is_empty()
                    && !local.starts_with('_')
                    && path.ends_with("__init__.py")
                {
                    out.reexports.insert((path.into(), *line, name.into()), local.into());
                }
                out.imports.insert(site);
            } else if !is_external(module) {
                let form = if module.starts_with('.') {
                    "relative import"
                } else if !name.is_empty() {
                    "from import"
                } else if module.contains('.') {
                    "dotted import"
                } else {
                    "import"
                };
                missed
                    .entry(form.into())
                    .or_default()
                    .push(format!("{path}:{line} ({module})"));
            }
        };
        if mappings.is_empty() {
            if let Some(module) = statement
                .strip_prefix("from ")
                .and_then(|s| s.split_whitespace().next())
            {
                resolve(module, "*", "*");
            }
        }
        for m in mappings {
            resolve(
                &m.source,
                if m.is_namespace { "" } else { &m.exported_name },
                &m.local_name,
            );
        }
    }
}
