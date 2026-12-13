//! `SwiftTypes::declaration_for`: the project's own declaration of the type a site names.

use resolve_swift_paths::is_type_kind;
use resolve_swift_paths::module_identity_of;
use resolve_swift_paths::pick_declaration;
use resolve_swift_paths::Scored;
use crate::swift_types::SwiftTypes;
use resolve_swift_paths::written_path;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Language;
use shared_model::Node;

impl SwiftTypes<'_> {
    /// The project's own declaration of the type a site names, when exactly one fits.
    ///
    /// `visible`, when given, keeps only the declarations the caller can see (`static_call_visible`) before the
    /// innermost-scope and tie rules run; the static-call consumers pass it, the type-target gate does not. Dropping a
    /// copy the caller cannot see never hands the call to a copy in no derivable module that would not have won without
    /// the filter: such a winner must be the unfiltered winner too, else nothing is found (a module-less copy is kept
    /// only because its module is unknown, which is no evidence the caller sees it over the dropped one).
    pub fn declaration_for(
        &self,
        name: &str,
        written: &str,
        r: &UnresolvedRef,
        from: Option<&Node>,
        visible: Option<&dyn Fn(&Node) -> bool>,
    ) -> Option<Node> {
        let scope = from.map_or("", |f| f.qualified_name.as_str());
        let flag = if visible.is_some() { "visible" } else { "" };
        let key = format!("{}\0{scope}\0{written}\0{name}\0{flag}", r.file_path);
        if let Some(hit) = self.memo.declaration.get(&key) {
            return hit;
        }
        let bare = !written.contains('.');
        let path = if bare {
            None
        } else {
            written_path(written, name)
        };
        let mut scored = Vec::new();
        for node in self.ctx.get_nodes_by_name(name) {
            if node.language != Language::Swift
                || !is_type_kind(node.kind)
                || self.is_extension(&node)
            {
                continue;
            }
            if let Some(path) = &path {
                if self.fits_path(&node, path) {
                    scored.push(Scored { node, depth: 0 });
                }
                continue;
            }
            let depth = if bare {
                self.bare_scope_depth(&node, from)
            } else {
                Some(0)
            };
            if let Some(depth) = depth {
                scored.push(Scored { node, depth });
            }
        }
        let found = match visible {
            None => pick_declaration(&scored, r),
            Some(visible) => {
                let seen: Vec<Scored> = scored
                    .iter()
                    .filter(|s| visible(&s.node))
                    .cloned()
                    .collect();
                match pick_declaration(&seen, r) {
                    Some(f) if seen.len() < scored.len() && module_identity_of(&f).is_none() => {
                        pick_declaration(&scored, r)
                            .is_some_and(|p| p.id == f.id)
                            .then_some(f)
                    }
                    other => other,
                }
            }
        };
        self.memo.declaration.put(key, found)
    }
}
