//! A public Rust definition needs a path through the library root or a public re-export.
use resolve_rust_context::{rust_uses_of, RustCx};
use resolve_rust_modules::rust_module_path;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
pub(super) struct Surface {
    types: BTreeMap<(String, String), String>,
    methods: Vec<(String, (String, String))>,
    pub modules: BTreeMap<String, Vec<String>>,
    pub functions: Vec<(String, String, String)>,
}

impl Surface {
    pub fn record_type(&mut self, n: &shared_model::Node, unit: &str) {
        use shared_model::NodeKind;
        if matches!(n.kind, NodeKind::Struct | NodeKind::Enum) {
            self.types.insert((unit.into(), n.name.clone()), n.id.clone());
            self.functions.push((n.file_path.clone(), n.name.clone(), n.id.clone()));
        }
    }

    /// Methods can wrap another item only when their enclosing type is exported.
    pub fn method(&mut self, n: &shared_model::Node, unit: &str) {
        if let Some((owner, _)) = n.qualified_name.rsplit_once("::") {
            self.methods.push((n.id.clone(), (unit.into(), owner.into())));
        }
    }

    pub fn exports(self, cx: RustCx, public: &mut BTreeSet<String>) {
        let mut paths = BTreeMap::new();
        for (file, name, id) in self.functions {
            let mut suffix = vec![name];
            let mut path = file;
            let mut visible = true;
            // The module resolver also knows about #[path], binary targets and custom lib roots.
            for _ in 0..64 {
                let info = paths.entry(path.clone()).or_insert_with(|| rust_module_path(&path, cx));
                let Some(info) = info.as_ref().filter(|p| p.crate_name.is_some()) else {
                    break;
                };
                let Some(parent) = &info.parent else {
                    if visible {
                        public.insert(id);
                    }
                    break;
                };
                let Some((_, module)) = info.module_path.rsplit_once("::") else {
                    break;
                };
                suffix.insert(0, module.into());
                visible &= self
                    .modules
                    .get(parent)
                    .is_some_and(|mods| mods.iter().any(|m| m == module));
                let uses = rust_uses_of(parent, cx);
                let source = cx.ctx.read_file(parent).unwrap_or_default();
                let outward = |at: usize| {
                    source
                        .get(..at)
                        .is_some_and(|before| before.trim_end().ends_with("pub"))
                };
                let exported = uses
                    .paths
                    .values()
                    .flatten()
                    .any(|p| p.is_pub && outward(p.at) && local(&p.segs) == suffix);
                let glob = uses
                    .glob_paths
                    .iter()
                    .any(|p| p.is_pub && outward(p.at) && local(&p.segs) == &suffix[..suffix.len() - 1]);
                if exported || glob {
                    visible = true;
                    suffix.drain(..suffix.len() - 1);
                }
                path = parent.clone();
            }
        }
        for (id, owner) in self.methods {
            if self.types.get(&owner).is_some_and(|ty| public.contains(ty)) {
                public.insert(id);
            }
        }
        for ty in self.types.values() {
            public.remove(ty);
        }
    }
}

fn local(parts: &[String]) -> &[String] {
    if parts.first().is_some_and(|s| s == "self" || s == "crate") {
        &parts[1..]
    } else {
        parts
    }
}
