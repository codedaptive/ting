use super::glob_capture_slots;
use super::step_glob_atom;
use super::GlobEvent;
use super::GlobNode;
use super::GlobSearch;
use super::GlobStep;
use std::rc::Rc;

pub(super) fn step_glob_node<'a>(
    search: &mut GlobSearch<'a>,
    node: &'a GlobNode,
    arena: &'a [GlobNode],
    backwards: bool,
    path: &[u16],
) -> GlobEvent<'a> {
    match node {
        GlobNode::Program(nodes) => {
            if let Some(root) = nodes.first() {
                search
                    .branch
                    .todo
                    .push(GlobStep::Node(root, nodes, backwards));
            }
        }
        GlobNode::Reference(slot) => {
            search
                .branch
                .todo
                .push(GlobStep::Node(&arena[*slot], arena, backwards))
        }
        GlobNode::Sequence(nodes) => {
            if backwards {
                search.branch.todo.extend(
                    nodes
                        .iter()
                        .map(|node| GlobStep::Node(node, arena, backwards)),
                );
            } else {
                search.branch.todo.extend(
                    nodes
                        .iter()
                        .rev()
                        .map(|node| GlobStep::Node(node, arena, backwards)),
                );
            }
        }
        GlobNode::Alternate(nodes) => {
            let mut nodes = nodes.iter();
            let Some(first) = nodes.next() else {
                return GlobEvent::Rejected;
            };
            for node in nodes.rev() {
                let mut choice = search.branch.clone();
                choice.todo.push(GlobStep::Node(node, arena, backwards));
                search.choices.push(choice);
            }
            search
                .branch
                .todo
                .push(GlobStep::Node(first, arena, backwards));
        }
        GlobNode::Repeat {
            body,
            minimum,
            once,
        } => search.branch.todo.push(GlobStep::Repeat {
            body,
            arena,
            backwards,
            minimum: *minimum,
            once: *once,
            slots: Rc::new(glob_capture_slots(body, arena)),
        }),
        _ => return step_glob_atom(search, node, arena, backwards, path),
    }
    GlobEvent::Continue
}
