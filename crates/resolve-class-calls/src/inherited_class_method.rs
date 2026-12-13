//! `inherited_class_method`: a method a supertype of some classes declares.

use std::collections::HashSet;

use resolve_method_owners::declared_supertypes;
use resolve_receiver_words::is_method_owner_kind;
use resolve_method_owners::owner_name;
use ::resolve_base::context::ResolutionContext;
use ::shared::Node;
use ::shared::NodeKind;

/// How many supertype levels the walk climbs (the fork's `depth < 5`).
const MAX_DEPTH: usize = 5;

/// The first method named `name` a supertype of `classes` declares, nearest level first (fork
/// `inheritedClassMethod`): each level's supertypes by name (`declared_supertypes`), their same-language owner
/// declarations, and in each declaration's file the first method of the name whose owner is that declaration. A class
/// already seen is not walked again. The fork's `kind` argument (name-matcher.ts:23192) is not taken: only a Ruby class
/// asks for a kind, and its ancestors are `ruby_ancestor_method`'s (`class_strategy_method`, :31107).
pub fn inherited_class_method(
    classes: &[Node],
    name: &str,
    ctx: &dyn ResolutionContext,
) -> Option<Node> {
    let mut seen: HashSet<String> = classes.iter().map(|c| c.id.clone()).collect();
    let mut frontier: Vec<Node> = classes.to_vec();
    for _ in 0..MAX_DEPTH {
        if frontier.is_empty() {
            break;
        }
        let mut next = Vec::new();
        for cls in &frontier {
            for sup in declared_supertypes(cls, ctx) {
                for decl in ctx.get_nodes_by_name(&sup) {
                    if decl.language != cls.language
                        || !is_method_owner_kind(&decl)
                        || !seen.insert(decl.id.clone())
                    {
                        continue;
                    }
                    let method = ctx
                        .get_nodes_in_file(&decl.file_path)
                        .into_iter()
                        .find(|n| {
                            n.kind == NodeKind::Method
                                && n.name == name
                                && owner_name(n).unwrap_or("") == decl.name
                        });
                    if method.is_some() {
                        return method;
                    }
                    next.push(decl);
                }
            }
        }
        frontier = next;
    }
    None
}
